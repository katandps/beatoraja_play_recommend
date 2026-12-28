use crate::score::{legacy_date, Judge, PlayerStatDiff};
use schemars::JsonSchema;
use serde::Serialize;

#[derive(Serialize, JsonSchema)]
pub struct PlayerStatsResponse {
    log: Vec<PlayerStat>,
}

impl From<model::PlayerStats> for PlayerStatsResponse {
    fn from(stats: model::PlayerStats) -> Self {
        Self {
            log: stats.log.into_iter().map(PlayerStat::from).collect(),
        }
    }
}

#[derive(Serialize, JsonSchema)]
struct PlayerStat {
    play_count: i32,
    clear_count: i32,
    play_time: i32,
    date: String,
    total_judge: Judge,
}

impl From<model::PlayerStat> for PlayerStat {
    fn from(stat: model::PlayerStat) -> Self {
        Self {
            play_count: stat.play_count.0,
            clear_count: stat.clear_count.0,
            play_time: stat.play_time.0,
            date: legacy_date(&stat.date),
            total_judge: Judge::new(stat.total_judge.judge()),
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct ScoreUploadResponse {
    upload_id: i32,
    upload_at: chrono::DateTime<chrono::Utc>,
    song_count: i64,
    stats: PlayerStatDiff,
    total_stats: PlayerStat,
}

impl From<model::ScoreUpload> for ScoreUploadResponse {
    fn from(upload: model::ScoreUpload) -> Self {
        Self {
            upload_id: upload.upload_id.get(),
            upload_at: upload.upload_at.0,
            song_count: upload.song_count,
            stats: PlayerStatDiff::from_model(upload.stats),
            total_stats: PlayerStat::from(upload.total_stats),
        }
    }
}
