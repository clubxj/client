use serde::{Deserialize, Serialize};

pub const VERSION: &str = "1";

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SwapOption {
    pub option: String,
    pub parents: Vec<String>,
    pub below_walk: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Swap {
    pub target: String,
    pub id: Option<i32>,
    pub options: Vec<SwapOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EntrySwaps {
    pub swaps: Vec<Swap>,
    pub alt: Vec<Swap>,
}

#[derive(Debug, Default)]
struct Segment {
    text: String,
    marker: Option<char>,
}

fn split(field: &str, separator: char) -> Vec<Segment> {
    let mut segments = vec![Segment::default()];
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        let segment = segments.last_mut().expect("segments starts with one");
        match c {
            '\\' => segment.text.extend(chars.next()),
            c if c == separator => segments.push(Segment::default()),
            c if segment.text.is_empty() && segment.marker.is_none() && "!#-".contains(c) => {
                segment.marker = Some(c)
            }
            c => segment.text.push(c),
        }
    }
    segments
}

fn fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        let field = fields.last_mut().expect("fields starts with one");
        match c {
            '\\' => {
                field.push(c);
                field.extend(chars.next());
            }
            ',' => fields.push(String::new()),
            c => field.push(c),
        }
    }
    fields
}

fn subject(field: &str) -> Option<(String, Option<i32>)> {
    let mut path = split(field, '>');
    let id = match path.first() {
        Some(first) if first.marker == Some('#') => {
            let id = first.text.parse().ok()?;
            path.remove(0);
            Some(id)
        }
        _ => None,
    };
    let target = path
        .iter()
        .map(|segment| match segment.marker {
            Some(marker) => format!("{marker}{}", segment.text),
            None => segment.text.clone(),
        })
        .collect::<Vec<_>>()
        .join(">");
    (id.is_some() || !target.is_empty()).then_some((target, id))
}

fn option(field: &str) -> Option<SwapOption> {
    let mut path = split(field, '>');
    let marker = path.first_mut()?.marker.take();
    let option = path.pop()?.text;
    if option.is_empty() || path.iter().any(|segment| segment.text.is_empty()) {
        return None;
    }
    Some(SwapOption {
        option,
        parents: path.into_iter().map(|segment| segment.text).collect(),
        below_walk: marker == Some('-'),
        hidden: marker == Some('!'),
    })
}

pub fn parse(text: &str) -> Result<Vec<Swap>, String> {
    let mut lines = text.lines();
    match lines.next().map(str::trim) {
        None | Some("") => return Ok(Vec::new()),
        Some(VERSION) => {}
        Some(other) => return Err(format!("unknown entry swap file version {other}")),
    }
    Ok(lines
        .filter_map(|line| {
            let fields = fields(line.trim_end_matches('\r'));
            let (target, id) = subject(fields.first()?)?;
            let options: Vec<SwapOption> = fields[1..].iter().filter_map(|f| option(f)).collect();
            (!options.is_empty()).then_some(Swap {
                target,
                id,
                options,
            })
        })
        .collect())
}

pub fn user_folder(path: &str) -> Option<String> {
    let segments: Vec<&str> = path.trim_start_matches("\\\\?\\").split('\\').collect();
    let users = (2..segments.len().saturating_sub(1)).find(|&i| {
        let id = segments[i + 1];
        segments[i].eq_ignore_ascii_case("users")
            && !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
    })?;
    Some(segments[..users + 2].join("\\"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(swap: &Swap) -> Vec<&str> {
        swap.options.iter().map(|o| o.option.as_str()).collect()
    }

    #[test]
    fn it_reads_targets_with_their_options_in_order() {
        let swaps = parse("1\nMan,Attack,Pickpocket\nOrdan,Trade\nCoal,Buy 50,Buy 10\n").unwrap();
        assert_eq!(swaps.len(), 3);
        assert_eq!(swaps[0].target, "Man");
        assert_eq!(names(&swaps[0]), ["Attack", "Pickpocket"]);
        assert_eq!(names(&swaps[2]), ["Buy 50", "Buy 10"]);
        assert!(swaps[0].options.iter().all(|o| !o.below_walk && !o.hidden));
    }

    #[test]
    fn it_reads_options_below_walk_here() {
        let swaps = parse("1\nHellhound,-Attack\n").unwrap();
        assert_eq!(swaps[0].target, "Hellhound");
        assert_eq!(
            swaps[0].options,
            [SwapOption {
                option: "Attack".into(),
                below_walk: true,
                ..SwapOption::default()
            }]
        );
    }

    #[test]
    fn it_reads_hidden_and_promoted_options() {
        let swaps =
            parse("1\nBook,Reminisce>History and Hearsay,Read,Wield,Examine,!Use\n").unwrap();
        let options = &swaps[0].options;
        assert_eq!(options[0].option, "History and Hearsay");
        assert_eq!(options[0].parents, ["Reminisce"]);
        assert_eq!(
            names(&swaps[0]),
            ["History and Hearsay", "Read", "Wield", "Examine", "Use"]
        );
        assert!(options[4].hidden && !options[4].below_walk);
        assert!(options[..4].iter().all(|o| !o.hidden));
    }

    #[test]
    fn it_unescapes_separators_and_markers() {
        let swaps = parse("1\nA\\,B,\\-Up,\\!Wow,x\\>y\n").unwrap();
        assert_eq!(swaps[0].target, "A,B");
        assert_eq!(names(&swaps[0]), ["-Up", "!Wow", "x>y"]);
        assert!(swaps[0].options.iter().all(|o| !o.below_walk && !o.hidden));
    }

    #[test]
    fn it_reads_targets_by_id() {
        let swaps = parse("1\n#4151,Wield\n#22>Ring,Rub\n").unwrap();
        assert_eq!((swaps[0].id, swaps[0].target.as_str()), (Some(4151), ""));
        assert_eq!((swaps[1].id, swaps[1].target.as_str()), (Some(22), "Ring"));
    }

    #[test]
    fn it_reads_an_empty_file() {
        assert!(parse("1\n").unwrap().is_empty());
        assert!(parse("").unwrap().is_empty());
    }

    #[test]
    fn it_refuses_an_unknown_version() {
        assert!(parse("2\nMan,Attack\n").is_err());
    }

    #[test]
    fn it_skips_lines_with_no_option() {
        assert!(parse("1\nOrdan\n,Trade\nMan,-\n").unwrap().is_empty());
    }

    #[test]
    fn it_finds_the_account_folder_of_a_handle_path() {
        let path = "\\\\?\\C:\\users\\a\\AppData\\Local\\Studio\\Game\\users\\750210\\Tracker.db";
        assert_eq!(
            user_folder(path).as_deref(),
            Some("C:\\users\\a\\AppData\\Local\\Studio\\Game\\users\\750210")
        );
    }

    #[test]
    fn it_finds_the_account_folder_itself() {
        assert_eq!(
            user_folder("C:\\Game\\users\\750210").as_deref(),
            Some("C:\\Game\\users\\750210")
        );
    }

    #[test]
    fn it_skips_a_numeric_windows_profile() {
        assert_eq!(
            user_folder("C:\\users\\1001\\AppData\\Local\\Game\\users\\750210\\x").as_deref(),
            Some("C:\\users\\1001\\AppData\\Local\\Game\\users\\750210")
        );
        assert_eq!(user_folder("C:\\users\\1001\\AppData\\x"), None);
    }

    #[test]
    fn it_ignores_other_paths() {
        assert_eq!(user_folder("C:\\Game\\data\\x.dat"), None);
        assert_eq!(user_folder("C:\\Game\\users\\Highlights\\x"), None);
    }
}
