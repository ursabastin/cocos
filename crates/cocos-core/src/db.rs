use crate::error::{CocosError, Result};
use crate::models::{
    BodyArea, Category, Exercise, ExerciseFilter, Routine, RoutineItem, SessionLog, Tempo,
};
use rusqlite::{Connection, params};
use std::path::Path;
use std::sync::Mutex;

/// Local SQLite database wrapper with WAL mode and FTS5 exercise search.
pub struct CocosDb {
    conn: Mutex<Connection>,
}

impl CocosDb {
    /// Opens (or creates) a local SQLite database at `path` and runs migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    /// Opens an in-memory SQLite database (useful for tests).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS exercises (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                category TEXT NOT NULL,
                body_area TEXT NOT NULL,
                primary_muscles_json TEXT NOT NULL,
                secondary_muscles_json TEXT NOT NULL,
                glb_path TEXT NOT NULL,
                anim_clip TEXT NOT NULL,
                default_hold_secs INTEGER NOT NULL,
                default_reps INTEGER NOT NULL,
                eccentric_secs INTEGER NOT NULL,
                hold_secs INTEGER NOT NULL,
                concentric_secs INTEGER NOT NULL,
                cues_json TEXT NOT NULL,
                mistakes_json TEXT NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS exercises_fts USING fts5(
                id UNINDEXED,
                name,
                primary_muscles,
                secondary_muscles,
                cues
            );

            CREATE TABLE IF NOT EXISTS routines (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS routine_items (
                routine_id TEXT NOT NULL,
                exercise_id TEXT NOT NULL,
                order_index INTEGER NOT NULL,
                sets INTEGER NOT NULL,
                target_value INTEGER NOT NULL,
                rest_seconds INTEGER NOT NULL,
                PRIMARY KEY (routine_id, order_index),
                FOREIGN KEY (routine_id) REFERENCES routines(id) ON DELETE CASCADE,
                FOREIGN KEY (exercise_id) REFERENCES exercises(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS session_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                routine_id TEXT,
                exercise_id TEXT NOT NULL,
                completed_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                duration_seconds INTEGER NOT NULL,
                FOREIGN KEY (exercise_id) REFERENCES exercises(id) ON DELETE CASCADE
            );
            ",
        )?;
        Ok(())
    }

    /// Inserts or updates a batch of exercises and refreshes their FTS5 index entries.
    pub fn upsert_exercises(&mut self, exercises: &[Exercise]) -> Result<()> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction()?;
        for ex in exercises {
            let primary_json = serde_json::to_string(&ex.primary_muscles)?;
            let secondary_json = serde_json::to_string(&ex.secondary_muscles)?;
            let cues_json = serde_json::to_string(&ex.cues)?;
            let mistakes_json = serde_json::to_string(&ex.common_mistakes)?;

            tx.execute(
                "INSERT INTO exercises (
                    id, name, category, body_area,
                    primary_muscles_json, secondary_muscles_json,
                    glb_path, anim_clip, default_hold_secs, default_reps,
                    eccentric_secs, hold_secs, concentric_secs,
                    cues_json, mistakes_json
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
                ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    category = excluded.category,
                    body_area = excluded.body_area,
                    primary_muscles_json = excluded.primary_muscles_json,
                    secondary_muscles_json = excluded.secondary_muscles_json,
                    glb_path = excluded.glb_path,
                    anim_clip = excluded.anim_clip,
                    default_hold_secs = excluded.default_hold_secs,
                    default_reps = excluded.default_reps,
                    eccentric_secs = excluded.eccentric_secs,
                    hold_secs = excluded.hold_secs,
                    concentric_secs = excluded.concentric_secs,
                    cues_json = excluded.cues_json,
                    mistakes_json = excluded.mistakes_json",
                params![
                    ex.id,
                    ex.name,
                    ex.category.as_str(),
                    ex.body_area.as_str(),
                    primary_json,
                    secondary_json,
                    ex.glb_path,
                    ex.anim_clip,
                    ex.default_hold_secs,
                    ex.default_reps,
                    ex.tempo.eccentric_secs,
                    ex.tempo.hold_secs,
                    ex.tempo.concentric_secs,
                    cues_json,
                    mistakes_json,
                ],
            )?;

            tx.execute("DELETE FROM exercises_fts WHERE id = ?1", params![ex.id])?;
            tx.execute(
                "INSERT INTO exercises_fts (id, name, primary_muscles, secondary_muscles, cues)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    ex.id,
                    ex.name,
                    ex.primary_muscles.join(" "),
                    ex.secondary_muscles.join(" "),
                    ex.cues.join(" "),
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Queries exercises using optional FTS5 text search, category, and body area filters.
    pub fn search_exercises(&self, filter: &ExerciseFilter) -> Result<Vec<Exercise>> {
        let mut sql = String::from(
            "SELECT e.id, e.name, e.category, e.body_area,
                    e.primary_muscles_json, e.secondary_muscles_json,
                    e.glb_path, e.anim_clip, e.default_hold_secs, e.default_reps,
                    e.eccentric_secs, e.hold_secs, e.concentric_secs,
                    e.cues_json, e.mistakes_json
             FROM exercises e ",
        );

        let mut conditions: Vec<String> = Vec::new();
        let mut bound_values: Vec<String> = Vec::new();

        if let Some(q) = filter
            .query
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            sql.push_str("INNER JOIN exercises_fts f ON f.id = e.id ");
            let fts_query = sanitize_fts_query(q);
            conditions.push("exercises_fts MATCH ?".to_string());
            bound_values.push(fts_query);
        }

        if let Some(cat) = filter.category {
            conditions.push("e.category = ?".to_string());
            bound_values.push(cat.as_str().to_string());
        }

        if let Some(area) = filter.body_area {
            conditions.push("e.body_area = ?".to_string());
            bound_values.push(area.as_str().to_string());
        }

        if !conditions.is_empty() {
            sql.push_str("WHERE ");
            sql.push_str(&conditions.join(" AND "));
            sql.push(' ');
        }

        sql.push_str("ORDER BY e.name ASC");

        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(bound_values.iter()), |row| {
            let cat_str: String = row.get(2)?;
            let area_str: String = row.get(3)?;
            let primary_json: String = row.get(4)?;
            let secondary_json: String = row.get(5)?;
            let cues_json: String = row.get(13)?;
            let mistakes_json: String = row.get(14)?;

            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                cat_str,
                area_str,
                primary_json,
                secondary_json,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, u16>(8)?,
                row.get::<_, u16>(9)?,
                row.get::<_, u16>(10)?,
                row.get::<_, u16>(11)?,
                row.get::<_, u16>(12)?,
                cues_json,
                mistakes_json,
            ))
        })?;

        let mut out = Vec::new();
        for r in rows {
            let (
                id,
                name,
                cat_str,
                area_str,
                primary_json,
                secondary_json,
                glb_path,
                anim_clip,
                default_hold_secs,
                default_reps,
                eccentric_secs,
                hold_secs,
                concentric_secs,
                cues_json,
                mistakes_json,
            ) = r?;

            let category = Category::from_db(&cat_str)
                .ok_or_else(|| CocosError::Validation(format!("unknown category: {cat_str}")))?;
            let body_area = BodyArea::from_db(&area_str)
                .ok_or_else(|| CocosError::Validation(format!("unknown body_area: {area_str}")))?;

            out.push(Exercise {
                id,
                name,
                category,
                body_area,
                primary_muscles: serde_json::from_str(&primary_json)?,
                secondary_muscles: serde_json::from_str(&secondary_json)?,
                glb_path,
                anim_clip,
                default_hold_secs,
                default_reps,
                tempo: Tempo {
                    eccentric_secs,
                    hold_secs,
                    concentric_secs,
                },
                cues: serde_json::from_str(&cues_json)?,
                common_mistakes: serde_json::from_str(&mistakes_json)?,
            });
        }
        Ok(out)
    }

    /// Saves or updates a routine and its ordered exercise items.
    pub fn save_routine(&mut self, routine: &Routine) -> Result<()> {
        if routine.id.trim().is_empty() || routine.name.trim().is_empty() {
            return Err(CocosError::Validation(
                "routine id and name must not be empty".to_string(),
            ));
        }

        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO routines (id, name, description)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 description = excluded.description",
            params![routine.id, routine.name, routine.description],
        )?;

        tx.execute(
            "DELETE FROM routine_items WHERE routine_id = ?1",
            params![routine.id],
        )?;

        for item in &routine.items {
            tx.execute(
                "INSERT INTO routine_items (
                    routine_id, exercise_id, order_index, sets, target_value, rest_seconds
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    routine.id,
                    item.exercise_id,
                    item.order_index,
                    item.sets,
                    item.target_value,
                    item.rest_seconds,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Loads all routines with their ordered items.
    pub fn list_routines(&self) -> Result<Vec<Routine>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut r_stmt = conn.prepare(
            "SELECT id, name, description FROM routines ORDER BY created_at ASC, name ASC",
        )?;
        let routine_rows = r_stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;

        let mut routines = Vec::new();
        for r in routine_rows {
            let (id, name, description) = r?;
            let mut i_stmt = conn.prepare(
                "SELECT exercise_id, order_index, sets, target_value, rest_seconds
                 FROM routine_items WHERE routine_id = ?1 ORDER BY order_index ASC",
            )?;
            let item_rows = i_stmt.query_map(params![id], |row| {
                Ok(RoutineItem {
                    exercise_id: row.get(0)?,
                    order_index: row.get(1)?,
                    sets: row.get(2)?,
                    target_value: row.get(3)?,
                    rest_seconds: row.get(4)?,
                })
            })?;

            let mut items = Vec::new();
            for item in item_rows {
                items.push(item?);
            }
            routines.push(Routine {
                id,
                name,
                description,
                items,
            });
        }
        Ok(routines)
    }

    /// Logs a completed exercise/routine session.
    pub fn log_session(
        &self,
        routine_id: Option<&str>,
        exercise_id: &str,
        duration_seconds: u32,
    ) -> Result<i64> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        conn.execute(
            "INSERT INTO session_logs (routine_id, exercise_id, duration_seconds)
             VALUES (?1, ?2, ?3)",
            params![routine_id, exercise_id, duration_seconds],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Returns the most recent session logs (newest first).
    pub fn recent_logs(&self, limit: usize) -> Result<Vec<SessionLog>> {
        let conn = self.conn.lock().expect("db mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, routine_id, exercise_id, completed_at, duration_seconds
             FROM session_logs ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(SessionLog {
                id: row.get(0)?,
                routine_id: row.get(1)?,
                exercise_id: row.get(2)?,
                completed_at: row.get(3)?,
                duration_seconds: row.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}

/// Converts user search text into a safe FTS5 prefix query (e.g. `"neck stretch"` -> `"neck* stretch*"`).
fn sanitize_fts_query(raw: &str) -> String {
    raw.split_whitespace()
        .filter_map(|token| {
            let cleaned: String = token
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if cleaned.is_empty() {
                None
            } else {
                Some(format!("{cleaned}*"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
