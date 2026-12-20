use cocos_core::load_exercises_from_str;

const STARTER_EXERCISES: &str = include_str!("../../../assets/exercises/exercises.json");

fn main() {
    let count = load_exercises_from_str(STARTER_EXERCISES)
        .map(|list| list.len())
        .unwrap_or(0);
    println!("Cocos — Native Windows Exercise & Stretching Studio ({count} starter movements)");
}
