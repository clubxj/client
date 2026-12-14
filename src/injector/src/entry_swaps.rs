use serde::{Deserialize, Serialize};

pub use decode::menu_swaps::Swap;
use decode::menu_swaps::{glob, option_key, subject_matches};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EntrySwaps {
    pub swaps: Vec<Swap>,
    pub alt: Vec<Swap>,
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

#[cfg(test)]
mod tests {
    use decode::menu_swaps::SwapOption;

    use super::*;

    fn swap(target: &str, path: &[&str], options: &[&str]) -> Vec<Swap> {
        let owned = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
        let options = options
            .iter()
            .map(|text| {
                let names: Vec<&str> = text.trim_start_matches('-').split('>').collect();
                let (option, parents) = names.split_last().unwrap();
                SwapOption {
                    option: (*option).to_owned(),
                    parents: owned(parents),
                    below_walk: text.starts_with('-'),
                    hidden: false,
                }
            })
            .collect();
        vec![Swap {
            target: target.to_owned(),
            id: None,
            path: owned(path),
            options,
        }]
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
        let swaps = swap("Book of the Dead", &[], &["Reminisce>History and Hearsay"]);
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
        let swaps = swap(
            "Book of the Dead",
            &[],
            &["Read", "Reminisce>History and Hearsay", "Use", "-Wield"],
        );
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
        let swaps = swap("Book of the Dead", &[], &["Reminisce>Nowhere"]);
        assert_eq!(
            lines(&place_promoted(book(&[]), &swaps, reminisce)),
            lines(&book(&[]).into_iter().map(|(e, _)| e).collect::<Vec<_>>())
        );
        let swaps = swap("Book of the Dead", &[], &["Reminisce>History and Hearsay"]);
        assert_eq!(place_promoted(book(&[]), &swaps, |_| None).len(), 6);
        let swaps = swap("Book of the Dead", &["Reminisce"], &["History and Hearsay"]);
        assert_eq!(place_promoted(book(&[]), &swaps, reminisce).len(), 6);
    }
}
