use std::time::Duration;

use super::*;

fn png(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "png")
}

#[test]
fn numbers_inside_names_sort_by_value() {
    let mut names = vec!["slide10.png", "Slide2.png", "slide1.png", "slide02.png", "intro.png"];
    names.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(names, ["intro.png", "slide1.png", "Slide2.png", "slide02.png", "slide10.png"]);
}

#[test]
fn a_folder_is_ordered_by_name_or_by_date_and_other_files_are_left_out() {
    let dir = std::env::temp_dir().join(format!("palto-show-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(dir.join("nested")).unwrap();
    for (name, age) in [("b.png", 10u64), ("a.png", 30), ("c.png", 20)] {
        let path = dir.join(name);
        std::fs::write(&path, b"x").unwrap();
        std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(SystemTime::now() - Duration::from_secs(age * 60)).unwrap();
    }
    std::fs::write(dir.join("notes.txt"), b"x").unwrap();
    std::fs::write(dir.join(".hidden.png"), b"x").unwrap();
    std::fs::write(dir.join("nested").join("deep.png"), b"x").unwrap();
    let names = |order| ordered_images(&dir, order, png).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
    assert_eq!(names(Order::Name), ["a.png", "b.png", "c.png"]);
    assert_eq!(names(Order::Date), ["a.png", "c.png", "b.png"], "oldest first");
    std::fs::remove_dir_all(dir).unwrap();
}
