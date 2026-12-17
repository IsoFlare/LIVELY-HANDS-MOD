//! Custom presets: named copies of the settings, kept beside the settings file.
use crate::config::Config;
use crate::ui::{clean_name, default_name, SLOTS};
use std::io;
use std::path::{Path, PathBuf};

const HEADER: &str = "# preset: ";

/// The file of one slot. (Slots 1 to 3 are the "My setup" files of earlier versions.)
pub fn path(dir: &Path, slot: usize) -> PathBuf {
    dir.join(format!("lively_hands-setup{}.txt", slot + 1))
}

/// The name written in a preset file; files from earlier versions have none.
pub fn name_of(text: &str, slot: usize) -> String {
    text.lines()
        .find_map(|line| line.strip_prefix(HEADER))
        .map(clean_name)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| default_name(slot))
}

/// Which slots hold a preset, and what each is called.
pub fn list(dir: &Path) -> [Option<String>; SLOTS] {
    std::array::from_fn(|i| std::fs::read_to_string(path(dir, i)).ok().map(|t| name_of(&t, i)))
}

/// Writes through a temporary file, so a crash cannot leave half a file.
fn write(path: PathBuf, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("tmp");
    std::fs::write(&part, text)?;
    std::fs::rename(part, path)
}

pub fn save(dir: &Path, slot: usize, name: &str, config: &Config) -> io::Result<()> {
    write(path(dir, slot), &format!("{HEADER}{}\n{}", clean_name(name), config.save()))
}

pub fn load(dir: &Path, slot: usize) -> Option<(Config, String)> {
    let text = std::fs::read_to_string(path(dir, slot)).ok()?;
    Some((Config::load(&text), name_of(&text, slot)))
}

pub fn rename(dir: &Path, slot: usize, name: &str) -> io::Result<()> {
    let text = std::fs::read_to_string(path(dir, slot))?;
    let rest: Vec<&str> = text.lines().filter(|l| !l.starts_with(HEADER)).collect();
    write(path(dir, slot), &format!("{HEADER}{}\n{}\n", clean_name(name), rest.join("\n")))
}

/// Copies a preset into the first empty slot and says which.
pub fn duplicate(dir: &Path, slot: usize) -> io::Result<usize> {
    let text = std::fs::read_to_string(path(dir, slot))?;
    let to = (0..SLOTS)
        .find(|&i| !path(dir, i).exists())
        .ok_or_else(|| io::Error::other("every slot is used"))?;
    let name = clean_name(&format!("{} copy", name_of(&text, slot)));
    let rest: Vec<&str> = text.lines().filter(|l| !l.starts_with(HEADER)).collect();
    write(path(dir, to), &format!("{HEADER}{name}\n{}\n", rest.join("\n")))?;
    Ok(to)
}

pub fn delete(dir: &Path, slot: usize) -> io::Result<()> {
    std::fs::remove_file(path(dir, slot))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::g;

    fn folder(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lively_hands_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_preset_keeps_its_name_and_every_setting() {
        let dir = folder("keep");
        let mut c = Config::preset(2);
        c.hands[0][0] = 0.2;
        save(&dir, 4, "Fast hands", &c).unwrap();
        let (back, name) = load(&dir, 4).unwrap();
        assert_eq!((back, name.as_str()), (c, "Fast hands"));
        assert_eq!(list(&dir)[4].as_deref(), Some("Fast hands"));
        assert!(list(&dir)[3].is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_setup_from_an_earlier_version_has_the_old_name() {
        let dir = folder("old");
        std::fs::write(path(&dir, 1), Config::default().save()).unwrap();
        assert_eq!(list(&dir)[1].as_deref(), Some("My setup 2"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn renaming_changes_only_the_name() {
        let dir = folder("rename");
        let mut c = Config::default();
        c.global[g::SPEED] = 1.5;
        save(&dir, 0, "One", &c).unwrap();
        rename(&dir, 0, "Two <b>").unwrap();
        let (back, name) = load(&dir, 0).unwrap();
        assert_eq!(name, "Two b");
        assert_eq!(back, c);
        // No header piles up.
        assert_eq!(std::fs::read_to_string(path(&dir, 0)).unwrap().matches(HEADER).count(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn copying_goes_to_the_first_empty_slot_and_deleting_empties_one() {
        let dir = folder("copy");
        let c = Config::preset(1);
        save(&dir, 0, "Calm mine", &c).unwrap();
        save(&dir, 1, "Other", &c).unwrap();
        assert_eq!(duplicate(&dir, 0).unwrap(), 2);
        assert_eq!(list(&dir)[2].as_deref(), Some("Calm mine copy"));
        assert_eq!(load(&dir, 2).unwrap().0, c);
        delete(&dir, 1).unwrap();
        assert!(list(&dir)[1].is_none());
        assert_eq!(duplicate(&dir, 0).unwrap(), 1);
        for i in 0..SLOTS {
            if !path(&dir, i).exists() {
                save(&dir, i, "Fill", &c).unwrap();
            }
        }
        assert!(duplicate(&dir, 0).is_err(), "nothing free");
        assert!(delete(&dir, 7).is_ok() && delete(&dir, 7).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn names_are_cleaned_for_files_and_buttons() {
        assert_eq!(clean_name("  Sword/../x  "), "Sword..x".replace('.', ""));
        assert_eq!(clean_name("abcdefghijklmnopqrstuvwxyz").chars().count(), crate::ui::NAME_LENGTH);
        assert_eq!(clean_name("***"), "");
    }
}
