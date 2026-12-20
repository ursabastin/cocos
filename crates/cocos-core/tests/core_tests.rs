use cocos_core::{
    BodyArea, Category, CocosDb, ExerciseFilter, Routine, RoutineItem, Tempo, TimerPhase,
    TimerState, build_catalog_from_glb, discover_glb_animations, load_exercises_from_str,
};

const SAMPLE_EXERCISES_JSON: &str = include_str!("../../../assets/exercises/exercises.json");

#[test]
fn discovers_all_glb_animations_into_catalog() {
    let glb_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/models/exercises.glb"
    );
    let bytes = std::fs::read(glb_path).expect("read exercises.glb");
    let clips = discover_glb_animations(&bytes).expect("parse glb animations");
    assert!(
        clips.len() >= 400,
        "expected 400+ clips, got {}",
        clips.len()
    );

    let starter = load_exercises_from_str(SAMPLE_EXERCISES_JSON).expect("valid exercises json");
    let catalog = build_catalog_from_glb(&starter, &clips, "assets/models/exercises.glb");
    assert!(catalog.len() >= 400);
}

#[test]
fn loads_starter_exercises_and_searches_with_fts5() {
    let exercises = load_exercises_from_str(SAMPLE_EXERCISES_JSON).expect("valid exercises json");
    assert_eq!(exercises.len(), 8);

    let mut db = CocosDb::open_in_memory().expect("in-memory db");
    db.upsert_exercises(&exercises).expect("upsert exercises");

    // FTS5 search by muscle/keyword (matches both title and cues)
    let neck_results = db
        .search_exercises(&ExerciseFilter {
            query: Some("neck".to_string()),
            ..Default::default()
        })
        .expect("search neck");
    assert!(neck_results.iter().any(|e| e.id == "neck-side-tilt"));

    let psoas_results = db
        .search_exercises(&ExerciseFilter {
            query: Some("Iliopsoas".to_string()),
            ..Default::default()
        })
        .expect("search Iliopsoas");
    assert_eq!(psoas_results.len(), 1);
    assert_eq!(psoas_results[0].id, "hip-flexor-half-kneel");

    // Category + BodyArea filter
    let stretch_legs = db
        .search_exercises(&ExerciseFilter {
            query: None,
            category: Some(Category::Stretch),
            body_area: Some(BodyArea::Legs),
        })
        .expect("filter legs stretch");
    assert_eq!(stretch_legs.len(), 1);
    assert_eq!(stretch_legs[0].id, "hamstring-hinge-stretch");
}

#[test]
fn saves_routines_and_logs_sessions() {
    let exercises = load_exercises_from_str(SAMPLE_EXERCISES_JSON).expect("valid exercises json");
    let mut db = CocosDb::open_in_memory().expect("in-memory db");
    db.upsert_exercises(&exercises).expect("upsert exercises");

    let routine = Routine {
        id: "desk-reset".to_string(),
        name: "5-Min Desk Reset".to_string(),
        description: "Quick neck, thoracic, and hip flexor release".to_string(),
        items: vec![
            RoutineItem {
                exercise_id: "neck-side-tilt".to_string(),
                order_index: 0,
                sets: 2,
                target_value: 30,
                rest_seconds: 10,
            },
            RoutineItem {
                exercise_id: "thoracic-open-book".to_string(),
                order_index: 1,
                sets: 2,
                target_value: 8,
                rest_seconds: 15,
            },
        ],
    };

    db.save_routine(&routine).expect("save routine");
    let loaded = db.list_routines().expect("list routines");
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].items.len(), 2);

    let log_id = db
        .log_session(Some("desk-reset"), "neck-side-tilt", 70)
        .expect("log session");
    assert!(log_id > 0);

    let logs = db.recent_logs(5).expect("recent logs");
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].exercise_id, "neck-side-tilt");
    assert_eq!(logs[0].duration_seconds, 70);
}

#[test]
fn timer_progresses_through_tempo_sets_and_rest() {
    let tempo = Tempo {
        eccentric_secs: 2,
        hold_secs: 3,
        concentric_secs: 1,
    };
    let mut timer = TimerState::new(2, 1, tempo, 5);
    assert_eq!(timer.phase, TimerPhase::Idle);

    timer.start();
    assert_eq!(timer.phase, TimerPhase::Prep);

    // 3s Prep -> Eccentric
    let t = timer.tick(3.0);
    assert!(t.phase_changed);
    assert_eq!(timer.phase, TimerPhase::Eccentric);

    // Pause blocks progression
    timer.toggle_pause();
    timer.tick(10.0);
    assert_eq!(timer.phase, TimerPhase::Eccentric);
    timer.toggle_pause();

    // 2s Eccentric -> Hold
    timer.tick(2.0);
    assert_eq!(timer.phase, TimerPhase::Hold);

    // 3s Hold -> Concentric
    timer.tick(3.0);
    assert_eq!(timer.phase, TimerPhase::Concentric);

    // 1s Concentric -> Set 1 complete -> Rest
    let t = timer.tick(1.0);
    assert!(t.rep_completed);
    assert!(t.set_completed);
    assert_eq!(timer.phase, TimerPhase::Rest);

    // 5s Rest -> Set 2 Eccentric
    timer.tick(5.0);
    assert_eq!(timer.current_set, 2);
    assert_eq!(timer.phase, TimerPhase::Eccentric);

    // Complete Set 2 (2 + 3 + 1 = 6s)
    let t = timer.tick(6.0);
    assert!(t.session_completed);
    assert_eq!(timer.phase, TimerPhase::Completed);
}
