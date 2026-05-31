use warp::Filter;
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::Arc;
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone)]
struct Shortcut {
    alias: String,
    value: String,
}

type Db = Arc<Mutex<Vec<Shortcut>>>;

fn load_shortcuts() -> Vec<Shortcut> {
    if let Ok(data) = fs::read_to_string("shortcuts.json") {
        serde_json::from_str(&data).unwrap_or_else(|_| vec![])
    } else {
        vec![
            Shortcut { alias: "g".to_string(), value: "https://google.com".to_string() },
            Shortcut { alias: "thanks".to_string(), value: "Thank you for your help!".to_string() },
        ]
    }
}

fn save_shortcuts(shortcuts: &Vec<Shortcut>) {
    fs::write("shortcuts.json", serde_json::to_string_pretty(shortcuts).unwrap()).unwrap();
}

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(load_shortcuts()));
    let db_filter = warp::any().map(move || db.clone());

    let get_shortcuts = warp::path("api")
        .and(warp::path("shortcuts"))
        .and(warp::get())
        .and(db_filter.clone())
        .map(|db: Db| {
            let shortcuts = db.lock().unwrap();
            warp::reply::json(&*shortcuts)
        });

    let add_shortcut = warp::path("api")
        .and(warp::path("shortcuts"))
        .and(warp::post())
        .and(warp::body::json())
        .and(db_filter.clone())
        .map(|new_shortcut: Shortcut, db: Db| {
            let mut shortcuts = db.lock().unwrap();
            shortcuts.retain(|s| s.alias != new_shortcut.alias);
            shortcuts.push(new_shortcut);
            save_shortcuts(&shortcuts);
            warp::reply::json(&"ok")
        });

    let delete_shortcut = warp::path("api")
        .and(warp::path("shortcuts"))
        .and(warp::path::param())
        .and(warp::delete())
        .and(db_filter)
        .map(|alias: String, db: Db| {
            let mut shortcuts = db.lock().unwrap();
            shortcuts.retain(|s| s.alias != alias);
            save_shortcuts(&shortcuts);
            warp::reply::json(&"ok")
        });

    let routes = get_shortcuts
        .or(add_shortcut)
        .or(delete_shortcut)
        .or(warp::fs::dir("public"));

    println!("🦀 Ruster running at http://localhost:8080");
    warp::serve(routes).run(([127, 0, 0, 1], 8080)).await;
}
