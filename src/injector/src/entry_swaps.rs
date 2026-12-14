use serde::{Deserialize, Serialize};

pub use decode::menu_swaps::{
    Swap, SwapOption, find, glob, hidden, option_key, plain, subject_matches, subject_name,
    untagged,
};

pub const VERSION: &str = "1";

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

fn subject(field: &str) -> Option<(Option<i32>, String, Vec<String>)> {
    let mut segments = split(field, '>');
    let id = match segments.first() {
        Some(first) if first.marker == Some('#') => {
            let id = first.text.parse().ok()?;
            segments.remove(0);
            Some(id)
        }
        _ => None,
    };
    let mut names = segments.into_iter().map(|segment| match segment.marker {
        Some(marker) => format!("{marker}{}", segment.text),
        None => segment.text,
    });
    let target = names.next().unwrap_or_default();
    let path = names.collect();
    (id.is_some() || target.chars().any(|c| c != '*')).then_some((id, target, path))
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
    match lines
        .next()
        .map(|line| line.trim_start_matches('\u{feff}').trim())
    {
        None | Some("") => return Ok(Vec::new()),
        Some(VERSION) => {}
        Some(other) => return Err(format!("unknown entry swap file version {other}")),
    }
    Ok(lines
        .filter_map(|line| {
            let fields = fields(line.trim_end_matches('\r'));
            let (id, target, path) = subject(fields.first()?)?;
            let options: Vec<SwapOption> = fields[1..].iter().filter_map(|f| option(f)).collect();
            (!options.is_empty()).then_some(Swap {
                target,
                id,
                path,
                options,
            })
        })
        .collect())
}

fn same_subject(a: &crate::MenuEntry, b: &crate::MenuEntry) -> bool {
    a.kind == b.kind && a.id == b.id && a.index == b.index && a.target == b.target
}

pub fn place_promoted(
    entries: Vec<(crate::MenuEntry, i32)>,
    swaps: &[Swap],
    children: impl Fn(&crate::MenuEntry) -> Option<Vec<String>>,
) -> Vec<crate::MenuEntry> {
    let mut lines = entries;
    let openers: Vec<crate::MenuEntry> = lines
        .iter()
        .map(|(entry, _)| entry)
        .filter(|opener| {
            swaps
                .iter()
                .filter(|swap| subject_matches(swap, &opener.target, opener.id))
                .flat_map(|swap| &swap.options)
                .any(|o| !o.hidden && o.parents.len() == 1 && glob(&o.parents[0], &opener.option))
        })
        .cloned()
        .collect();
    for opener in openers {
        for child in children(&opener).unwrap_or_default() {
            let Some(key) = option_key(swaps, &opener.target, opener.id, &child, &[&opener.option])
            else {
                continue;
            };
            let line = crate::MenuEntry {
                option: child,
                submenu: false,
                ..opener.clone()
            };
            let ours = |(entry, _): &(crate::MenuEntry, i32)| same_subject(entry, &line);
            if lines
                .iter()
                .any(|l| ours(l) && l.0.option.eq_ignore_ascii_case(&line.option))
            {
                continue;
            }
            let group = |k: i32| k.signum() == key.signum() || (key > 0 && k == 0);
            let at = lines
                .iter()
                .position(|l| ours(l) && l.1 < key && group(l.1))
                .or_else(|| {
                    lines
                        .iter()
                        .rposition(|l| ours(l) && group(l.1))
                        .map(|last| last + 1)
                })
                .unwrap_or(lines.len());
            lines.insert(at, (line, key));
        }
    }
    lines.into_iter().map(|(entry, _)| entry).collect()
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

    fn entry(option: &str, target: &str, id: i32) -> crate::MenuEntry {
        crate::MenuEntry {
            option: option.into(),
            target: target.into(),
            raw_target: target.into(),
            id,
            index: 0,
            action: 0,
            priority: 0,
            x: 0,
            y: 0,
            kind: 7,
            submenu: false,
        }
    }

    fn lines(entries: &[crate::MenuEntry]) -> Vec<String> {
        entries
            .iter()
            .map(|e| format!("{} {}", e.option, e.target).trim_end().to_owned())
            .collect()
    }

    fn book(keys: &[i32]) -> Vec<(crate::MenuEntry, i32)> {
        ["Wield", "Reminisce", "Read", "Use", "Examine", "Cancel"]
            .into_iter()
            .zip(keys.iter().copied().chain(std::iter::repeat(0)))
            .map(|(option, key)| match option {
                "Cancel" => (entry(option, "", -1), 0),
                _ => (entry(option, "Book of the Dead", 9764864), key),
            })
            .collect()
    }

    fn reminisce(parent: &crate::MenuEntry) -> Option<Vec<String>> {
        (parent.option == "Reminisce").then(|| {
            vec![
                "Lunch by the Lancalliums".to_owned(),
                "History and Hearsay".to_owned(),
            ]
        })
    }

    #[test]
    fn a_promoted_option_goes_first_when_its_key_is_highest() {
        let swaps = parse("1\nBook of the Dead,Reminisce>History and Hearsay\n").unwrap();
        let entries = place_promoted(book(&[]), &swaps, reminisce);
        assert_eq!(
            lines(&entries)[..3],
            [
                "History and Hearsay Book of the Dead",
                "Wield Book of the Dead",
                "Reminisce Book of the Dead"
            ]
        );
        assert_eq!(entries[0].id, 9764864);
        assert!(!entries[0].submenu);
    }

    #[test]
    fn a_promoted_option_sits_by_its_key_among_its_items_lines() {
        let swaps =
            parse("1\nBook of the Dead,Read,Reminisce>History and Hearsay,Use,-Wield\n").unwrap();
        let book = |option| entry(option, "Book of the Dead", 9764864);
        let sorted = vec![
            (book("Read"), 3),
            (book("Use"), 1),
            (book("Reminisce"), 0),
            (book("Examine"), 0),
            (entry("Cancel", "", -1), 0),
            (book("Wield"), -1),
        ];
        assert_eq!(
            lines(&place_promoted(sorted, &swaps, reminisce)),
            [
                "Read Book of the Dead",
                "History and Hearsay Book of the Dead",
                "Use Book of the Dead",
                "Reminisce Book of the Dead",
                "Examine Book of the Dead",
                "Cancel",
                "Wield Book of the Dead"
            ]
        );
    }

    #[test]
    fn a_promoted_option_the_opener_doesnt_offer_is_left_out() {
        let swaps = parse("1\nBook of the Dead,Reminisce>Nowhere\n").unwrap();
        assert_eq!(
            lines(&place_promoted(book(&[]), &swaps, reminisce)),
            lines(&book(&[]).into_iter().map(|(e, _)| e).collect::<Vec<_>>())
        );
        let swaps = parse("1\nBook of the Dead,Reminisce>History and Hearsay\n").unwrap();
        assert_eq!(place_promoted(book(&[]), &swaps, |_| None).len(), 6);
        let swaps = parse("1\nBook of the Dead>Reminisce,History and Hearsay\n").unwrap();
        assert_eq!(place_promoted(book(&[]), &swaps, reminisce).len(), 6);
    }

    #[test]
    fn find_matches_by_id_or_name() {
        let swaps =
            parse("1\n#4151,Wield\n#22>Ring,Rub\n#7>Man>Talk,Pay\nHellhound,-Attack\n").unwrap();
        assert_eq!(
            find(&swaps, "Abyssal whip", 4151).map(|s| s.id),
            Some(Some(4151))
        );
        assert!(find(&swaps, "Abyssal whip", 4152).is_none());
        assert_eq!(
            find(&swaps, "Ring of dueling(8)", 22).map(|s| s.id),
            Some(Some(22))
        );
        assert!(find(&swaps, "Man", 7).is_none());
        assert!(find(&swaps, "Hellhound (level-122)", 104).is_some());
        assert!(find(&swaps, "", 0).is_none());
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
        let swaps = parse("1\n#4151,Wield\n#22>Ring,Rub\n#22>Ring>Rub,Duel Arena\n").unwrap();
        assert_eq!((swaps[0].id, swaps[0].target.as_str()), (Some(4151), ""));
        assert_eq!((swaps[1].id, swaps[1].target.as_str()), (Some(22), "Ring"));
        assert!(swaps[1].path.is_empty());
        assert_eq!(swaps[2].path, ["Rub"]);
    }

    #[test]
    fn it_reads_a_submenu_lists_path() {
        let swaps = parse("1\nBook>Reminisce,History and Hearsay\nA\\>B,Use\n").unwrap();
        assert_eq!(swaps[0].target, "Book");
        assert_eq!(swaps[0].path, ["Reminisce"]);
        assert_eq!((swaps[1].target.as_str(), swaps[1].path.len()), ("A>B", 0));
    }

    #[test]
    fn it_skips_subjects_of_only_stars() {
        assert!(parse("1\n*,Use\n**,Drop\n").unwrap().is_empty());
        assert_eq!(parse("1\n#5>*,Use\n").unwrap()[0].id, Some(5));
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
