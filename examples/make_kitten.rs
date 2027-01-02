//! Builds the two kittens of the course, assets/course/Kitten.ply and KittenWalk.ply, out of the pictures in assets/course/cat.
//! cargo run --no-default-features --example make_kitten
#![allow(dead_code)]
#[path = "../src/ui/course/cast.rs"]
mod cast;
fn main() {
    for (file, whole) in [("Kitten", true), ("KittenWalk", false)] {
        let out = std::path::PathBuf::from(format!("assets/course/{file}.ply"));
        let _ = std::fs::remove_file(&out);
        ply::document::save(&out, &cast::make_cat(whole).unwrap(), None).unwrap();
    }
}
