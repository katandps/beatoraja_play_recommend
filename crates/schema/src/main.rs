use schema::account;
use schema::score;
use schema::song;
use schemars::schema_for;

fn main() {
    let schemas = vec![
        ("account", schema_for!(account::AccountResponse)),
        ("ranking", schema_for!(schema::ranking::RankingResponse)),
        ("song", schema_for!(song::SongResponse)),
        ("score_upload_info", schema_for!(score::ScoreUploadInfo)),
        ("users", schema_for!(Vec<account::VisibleAccountResponse>)),
        ("songs", schema_for!(Vec<song::SongListItem>)),
        ("detail", schema_for!(score::DetailResponse)),
        ("score", schema_for!(score::ScoreResponse)),
        ("stats", schema_for!(schema::status::PlayerStatsResponse)),
        (
            "uploads",
            schema_for!(Vec<schema::status::ScoreUploadResponse>),
        ),
        ("tables", schema_for!(Vec<schema::table::TableResponse>)),
        (
            "custom_table_header",
            schema_for!(schema::table::CustomTableHeaderResponse),
        ),
        (
            "custom_table_body",
            schema_for!(Vec<schema::table::ChartResponse>),
        ),
    ];

    for (name, schema) in schemas {
        write_schema_file(&schema, "target/schemas", &format!("{}.json", name));
    }
}

fn write_schema_file(schema: &schemars::Schema, out_dir: &str, file_name: &str) {
    use serde_json::to_string_pretty;
    use std::fs;
    use std::path::Path;

    let out_path = format!("{}/{}", out_dir, file_name);
    if !Path::new(out_dir).exists() {
        fs::create_dir_all(out_dir).expect("Failed to create output directory");
    }
    let json = to_string_pretty(schema).expect("Failed to serialize schema");
    fs::write(&out_path, json).expect("Failed to write schema file");
    println!("Schema written to {}", out_path);
}
