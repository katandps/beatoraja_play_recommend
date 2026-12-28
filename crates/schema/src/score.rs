use schemars::JsonSchema;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ScoreUploadInfo {
    upload_id: UploadID,
    user_id: UserId,
    user_name: UserName,
    stats: PlayerStatDiff,
    score: DetailScore,
    songs: Vec<crate::song::SongResponse>,
}

impl ScoreUploadInfo {
    pub fn new(
        upload: model::ScoreUploadInfo,
        scores: model::DetailScore,
        unregistered_songs: Vec<crate::song::SongResponse>,
    ) -> Self {
        Self {
            upload_id: upload.upload_id.get(),
            user_id: upload.user_id.get(),
            user_name: upload.user_name.to_string(),
            stats: PlayerStatDiff::new(upload.stat),
            score: DetailScore::new(scores),
            songs: unregistered_songs,
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct PlayerStatDiff {
    before_date: PlayedAt,
    after_date: PlayedAt,
    play_count: PlayCount,
    clear_count: ClearCount,
    play_time: PlayTime,
    total_judge: Judge,
}

impl PlayerStatDiff {
    pub fn new(stats: model::PlayerStatDiff) -> Self {
        Self::with_date_format(stats, |date| date.to_rfc3339())
    }

    pub(crate) fn from_model(stats: model::PlayerStatDiff) -> Self {
        Self::with_date_format(stats, legacy_date)
    }

    fn with_date_format(
        stats: model::PlayerStatDiff,
        date: fn(&model::UpdatedAt) -> String,
    ) -> Self {
        Self {
            before_date: date(stats.before_date()),
            after_date: date(stats.after_date()),
            play_count: stats.play_count().0,
            clear_count: stats.clear_count().0,
            play_time: stats.play_time().0,
            total_judge: Judge::new(stats.total_judge().judge()),
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct Judge {
    early_pgreat: JudgeCount,
    late_pgreat: JudgeCount,
    early_great: JudgeCount,
    late_great: JudgeCount,
    early_good: JudgeCount,
    late_good: JudgeCount,
    early_bad: JudgeCount,
    late_bad: JudgeCount,
    early_poor: JudgeCount,
    late_poor: JudgeCount,
    early_miss: JudgeCount,
    late_miss: JudgeCount,
}

impl Judge {
    pub fn new(judge: &model::Judge) -> Self {
        Self {
            early_pgreat: judge.early_pgreat,
            late_pgreat: judge.late_pgreat,
            early_great: judge.early_great,
            late_great: judge.late_great,
            early_good: judge.early_good,
            late_good: judge.late_good,
            early_bad: judge.early_bad,
            late_bad: judge.late_bad,
            early_poor: judge.early_poor,
            late_poor: judge.late_poor,
            early_miss: judge.early_miss,
            late_miss: judge.late_miss,
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ScoreDetail {
    max_combo: MaxCombo,
    score: Option<ScoreSnap>,
    min_bp: Option<MinBPSnap>,
    clear_type: Option<ClearTypeSnap>,
    updated_at: UpdatedAt,
    updated_at_before_period: UpdatedAt,
    play_count: PlayCount,
}

impl ScoreDetail {
    pub fn new(detail: model::ScoreDetail) -> Self {
        Self::with_date_format(detail, |date| date.to_rfc3339())
    }

    fn from_model(detail: model::ScoreDetail) -> Self {
        Self::with_date_format(detail, legacy_date)
    }

    fn with_date_format(detail: model::ScoreDetail, date: fn(&model::UpdatedAt) -> String) -> Self {
        Self {
            max_combo: detail.max_combo().0,
            score: detail
                .score()
                .cloned()
                .map(|snap| ScoreSnap::with_date_format(snap, date)),
            min_bp: detail
                .min_bp()
                .cloned()
                .map(|snap| MinBPSnap::with_date_format(snap, date)),
            clear_type: detail
                .clear_type()
                .cloned()
                .map(|snap| ClearTypeSnap::with_date_format(snap, date)),
            updated_at: date(detail.updated_at()),
            updated_at_before_period: date(detail.updated_at_before_period()),
            play_count: detail.play_count().0,
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct MinBPSnap {
    current: MinBP,
    updated_at: UpdatedAt,
    before: MinBP,
}

impl MinBPSnap {
    pub fn new(snap: model::MinBPSnap) -> Self {
        Self::with_date_format(snap, |date| date.to_rfc3339())
    }

    fn with_date_format(snap: model::MinBPSnap, date: fn(&model::UpdatedAt) -> String) -> Self {
        Self {
            current: snap.current.0,
            updated_at: date(&snap.updated_at),
            before: snap.before.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ClearTypeSnap {
    current: ClearCount,
    updated_at: UpdatedAt,
    before: ClearCount,
}

impl ClearTypeSnap {
    pub fn new(snap: model::ClearTypeSnap) -> Self {
        Self::with_date_format(snap, |date| date.to_rfc3339())
    }

    fn with_date_format(snap: model::ClearTypeSnap, date: fn(&model::UpdatedAt) -> String) -> Self {
        Self {
            current: snap.current,
            updated_at: date(&snap.updated_at),
            before: snap.before,
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct ScoreSnap {
    current: ExScore,
    updated_at: UpdatedAt,
    before: ExScore,
}

impl ScoreSnap {
    pub fn new(snap: model::ScoreSnap) -> Self {
        Self::with_date_format(snap, |date| date.to_rfc3339())
    }

    fn with_date_format(snap: model::ScoreSnap, date: fn(&model::UpdatedAt) -> String) -> Self {
        Self {
            current: snap.current.ex_score(),
            updated_at: date(&snap.updated_at),
            before: snap.before.ex_score(),
        }
    }
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
pub struct DetailScore(HashMap<String, ScoreDetail>);

impl DetailScore {
    fn new(scores: model::DetailScore) -> Self {
        Self(
            scores
                .0
                .into_iter()
                .map(|(k, v)| (k.to_string(), ScoreDetail::new(v)))
                .collect(),
        )
    }

    fn from_model(scores: model::DetailScore) -> Self {
        Self(
            scores
                .0
                .into_iter()
                .map(|(k, v)| (k.to_string(), ScoreDetail::from_model(v)))
                .collect(),
        )
    }
}

pub(crate) fn legacy_date(date: &model::UpdatedAt) -> String {
    date.datetime()
        .to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
}

#[derive(Serialize, JsonSchema)]
pub struct DetailResponse {
    user_id: UserId,
    user_name: UserName,
    score: DetailScore,
}

impl From<model::DetailResponse> for DetailResponse {
    fn from(detail: model::DetailResponse) -> Self {
        Self {
            user_id: detail.user_id.get(),
            user_name: detail.user_name,
            score: DetailScore::from_model(detail.score),
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct ScoreResponse {
    clear: String,
    updated_at: String,
    judge: Judge,
    score: i32,
    max_combo: i32,
    play_count: i32,
    clear_count: i32,
    min_bp: i32,
    log: Vec<Snapshot>,
}

impl From<model::Score> for ScoreResponse {
    fn from(score: model::Score) -> Self {
        Self {
            clear: score.clear.to_string(),
            updated_at: legacy_date(&score.updated_at),
            judge: Judge::new(&score.judge),
            score: score.score.ex_score(),
            max_combo: score.max_combo.0,
            play_count: score.play_count.0,
            clear_count: score.clear_count.0,
            min_bp: score.min_bp.0,
            log: score.log.0.into_iter().map(Snapshot::from).collect(),
        }
    }
}

#[derive(Serialize, JsonSchema)]
struct Snapshot {
    clear_type: String,
    score: i32,
    max_combo: i32,
    min_bp: i32,
    updated_at: String,
    upload_id: i32,
}

impl From<model::SnapShot> for Snapshot {
    fn from(snap: model::SnapShot) -> Self {
        Self {
            clear_type: snap.clear_type.to_string(),
            score: snap.score.ex_score(),
            max_combo: snap.max_combo.0,
            min_bp: snap.min_bp.0,
            updated_at: legacy_date(&snap.updated_at),
            upload_id: snap.upload_id.get(),
        }
    }
}

pub type UpdatedAt = String;
pub type PlayCount = i32;
pub type ClearCount = i32;
pub type MaxCombo = i32;
pub type MinBP = i32;
pub type UploadID = i32;
pub type UserId = i32;
pub type UserName = String;
pub type PlayTime = i32;
pub type JudgeCount = i32;
pub type ExScore = i32;
pub type UploadAt = String;
pub type PlayedAt = String;
