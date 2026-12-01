use std::{
    collections::HashSet,
    fmt,
    path::{Path, PathBuf},
};

use mlua::Lua;

use crate::sandbox::{
    Require, module_candidates, module_not_found, normalize, require_target, sdk_source,
};

#[derive(Debug, PartialEq)]
pub struct Problem {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub kind: &'static str,
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}({},{}): {}: {}",
            self.file, self.line, self.column, self.kind, self.message
        )
    }
}

pub fn check(files: &[(String, String)], sdk_dir: Option<&Path>) -> Vec<Problem> {
    let known: HashSet<PathBuf> = files
        .iter()
        .map(|(name, _)| normalize(Path::new(name)))
        .collect();
    let lua = Lua::new();
    let mut problems = Vec::new();
    for (name, source) in files {
        if let Err(error) = lua
            .load(source.as_str())
            .set_name(format!("={name}"))
            .into_function()
        {
            problems.push(compile_problem(name, &error));
            continue;
        }
        let dir = normalize(Path::new(name))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        for (offset, path) in requires(source) {
            let message = match require_target(&path) {
                Ok(Require::Sdk(module)) => sdk_source(module, sdk_dir).err(),
                Ok(Require::Relative) => {
                    let candidates = module_candidates(&dir, &path);
                    (!candidates.iter().any(|c| known.contains(c)))
                        .then(|| module_not_found(&path, &candidates))
                }
                Err(message) => Some(message),
            };
            if let Some(message) = message {
                let (line, column) = position(source, offset);
                problems.push(Problem {
                    file: name.clone(),
                    line,
                    column,
                    kind: "RequireError",
                    message,
                });
            }
        }
    }
    problems
}

fn compile_problem(name: &str, error: &mlua::Error) -> Problem {
    let text = match error {
        mlua::Error::SyntaxError { message, .. } => message.clone(),
        other => other.to_string(),
    };
    let located = text
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix(':'))
        .and_then(|rest| rest.split_once(": "))
        .and_then(|(line, message)| Some((line.parse().ok()?, message)));
    let (line, message) = located.unwrap_or((1, text.as_str()));
    Problem {
        file: name.to_owned(),
        line,
        column: 1,
        kind: "CompileError",
        message: message.to_owned(),
    }
}

fn position(source: &str, offset: usize) -> (usize, usize) {
    let before = &source.as_bytes()[..offset];
    let line_start = before
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |i| i + 1);
    (
        before.iter().filter(|&&b| b == b'\n').count() + 1,
        offset - line_start + 1,
    )
}

fn requires(source: &str) -> Vec<(usize, String)> {
    let bytes = source.as_bytes();
    let mut found = Vec::new();
    let mut member = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            i = skip_comment(bytes, i + 2);
        } else if b == b'.' && bytes.get(i + 1) == Some(&b'.') {
            member = false;
            i += 2;
        } else if b == b'.' || b == b':' {
            member = true;
            i += 1;
        } else if matches!(b, b'"' | b'\'' | b'`') || long_level(bytes, i).is_some() {
            member = false;
            i = literal(bytes, i).0;
        } else if b.is_ascii_alphabetic() || b == b'_' {
            let end = i + bytes[i..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
                .count();
            if &bytes[i..end] == b"require"
                && !member
                && let Some(path) = call_argument(bytes, end)
            {
                found.push((i, path));
            }
            member = false;
            i = end;
        } else {
            if !b.is_ascii_whitespace() {
                member = false;
            }
            i += 1;
        }
    }
    found
}

fn call_argument(bytes: &[u8], from: usize) -> Option<String> {
    let start = skip_blank(bytes, from);
    if bytes.get(start) != Some(&b'(') {
        return literal(bytes, start).1;
    }
    let (end, path) = literal(bytes, skip_blank(bytes, start + 1));
    (bytes.get(skip_blank(bytes, end)) == Some(&b')'))
        .then_some(path)
        .flatten()
}

fn skip_blank(bytes: &[u8], mut i: usize) -> usize {
    loop {
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        if bytes.get(i) == Some(&b'-') && bytes.get(i + 1) == Some(&b'-') {
            i = skip_comment(bytes, i + 2);
        } else {
            return i;
        }
    }
}

fn skip_comment(bytes: &[u8], i: usize) -> usize {
    match long_level(bytes, i) {
        Some(level) => long_end(bytes, i + level + 2, level).1,
        None => bytes[i..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |n| i + n),
    }
}

fn long_level(bytes: &[u8], i: usize) -> Option<usize> {
    if bytes.get(i) != Some(&b'[') {
        return None;
    }
    let level = bytes[i + 1..].iter().take_while(|&&b| b == b'=').count();
    (bytes.get(i + 1 + level) == Some(&b'[')).then_some(level)
}

fn long_end(bytes: &[u8], from: usize, level: usize) -> (Option<usize>, usize) {
    let mut close = vec![b']'];
    close.extend(std::iter::repeat_n(b'=', level));
    close.push(b']');
    bytes[from..]
        .windows(close.len())
        .position(|window| window == close.as_slice())
        .map_or((None, bytes.len()), |n| {
            (Some(from + n), from + n + close.len())
        })
}

fn literal(bytes: &[u8], i: usize) -> (usize, Option<String>) {
    let text = |content: &[u8]| Some(String::from_utf8_lossy(content).into_owned());
    if let Some(level) = long_level(bytes, i) {
        let mut from = i + level + 2;
        if bytes.get(from) == Some(&b'\n') {
            from += 1;
        }
        return match long_end(bytes, from, level) {
            (Some(close), end) => (end, text(&bytes[from..close])),
            (None, end) => (end, None),
        };
    }
    let Some(&quote) = bytes.get(i).filter(|b| matches!(b, b'"' | b'\'' | b'`')) else {
        return (i, None);
    };
    let mut j = i + 1;
    let mut plain = true;
    while let Some(&b) = bytes.get(j) {
        if b == quote {
            return (j + 1, plain.then(|| text(&bytes[i + 1..j])).flatten());
        }
        if b == b'\n' && quote != b'`' {
            return (j, None);
        }
        if b == b'\\' {
            plain = false;
            j += 1;
        } else if b == b'{' && quote == b'`' {
            plain = false;
        }
        j += 1;
    }
    (bytes.len(), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(name, source)| ((*name).to_owned(), (*source).to_owned()))
            .collect()
    }

    fn found(source: &str) -> Vec<String> {
        requires(source).into_iter().map(|(_, path)| path).collect()
    }

    #[test]
    fn finds_literal_requires_outside_comments_and_strings() {
        let source = r#"local A = require("@volcren/host")
local B = require '@volcren/walker'
local C = require [[./util]]
local D = require ( -- why
    "./other" )
-- require("./commented")
--[==[ require("./long") ]==]
local s = "require('./string')"
local t = [[require("./long string")]]
local u = x.require("./method") .. y:require("./call")
local v = "a" ..require("./after_concat")
local w = require(name)
local e = require("./escaped\u{41}")
local i = require(`./interpolated{n}`)
local p = require("./a" .. "b")
"#;
        assert_eq!(
            found(source),
            [
                "@volcren/host",
                "@volcren/walker",
                "./util",
                "./other",
                "./after_concat"
            ]
        );
    }

    #[test]
    fn accepts_sdk_modules_and_the_revisions_own_files() {
        let problems = check(
            &files(&[
                (
                    "main.luau",
                    "local Host = require('@volcren/host')\nlocal Util = require('./util')\nreturn Host, Util",
                ),
                ("util.luau", "return {}"),
            ]),
            None,
        );
        assert_eq!(problems, []);
    }

    #[test]
    fn reports_requires_the_injector_would_refuse() {
        let problems = check(
            &files(&[(
                "main.luau",
                "local A = require(\"@volcren//anvil\")\nlocal B = require('@volcren/nope')\n  local C = require('./missing')\nlocal D = require('walker')",
            )]),
            None,
        );
        let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
        assert_eq!(
            lines,
            [
                "main.luau(1,11): RequireError: cannot require '@volcren//anvil': paths start with '@volcren/', './' or '../'",
                "main.luau(2,11): RequireError: module '@volcren/nope' isn't in the SDK",
                "main.luau(3,13): RequireError: module './missing' not found, tried: missing.luau, missing.lua, missing/init.luau",
                "main.luau(4,11): RequireError: cannot require 'walker': paths start with '@volcren/', './' or '../'",
            ]
        );
    }

    #[test]
    fn relative_requires_resolve_from_the_requiring_file() {
        let problems = check(
            &files(&[
                ("main.luau", "return require('./lib/a')"),
                ("lib/a.luau", "return require('../b')"),
                ("b.luau", "return require('./lib/a')"),
            ]),
            None,
        );
        assert_eq!(problems, []);
    }

    #[test]
    fn reports_compile_errors_with_their_line() {
        let problems = check(
            &files(&[("bad.luau", "local x = 1\nlocal y = = 2\n")]),
            None,
        );
        assert_eq!(problems.len(), 1);
        assert_eq!((problems[0].line, problems[0].kind), (2, "CompileError"));
        assert!(
            !problems[0].message.starts_with("bad.luau"),
            "{}",
            problems[0].message
        );
    }
}
