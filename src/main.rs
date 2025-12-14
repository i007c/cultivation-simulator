mod app;
mod logger;
mod game;

fn main() {
    log::set_logger(&logger::MasterLogger).expect("log failed");
    log::set_max_level(log::LevelFilter::Debug);

    let native_options = eframe::NativeOptions {
        persistence_path: Some("./pref.json".into()),
        ..Default::default()
    };

    eframe::run_native(
        "00-team-test-app",
        native_options,
        Box::new(|cc| Ok(Box::new(app::SimApp::new(cc)))),
    )
    .unwrap();
}
