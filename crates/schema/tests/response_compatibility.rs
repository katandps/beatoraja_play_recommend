use model::{
    ClearType, DetailScore, Judge, PlayCount, PlayTime, PlayerStat, PlayerStatDiff, PlayerStats,
    Score, ScoreUpload, SnapShot, SnapShots, TotalJudge, UpdatedAt, UploadAt, UploadId, UserId,
    UserName,
};
use serde_json::{json, to_value};
use std::collections::HashMap;

fn judge_json(early_pgreat: i32, early_great: i32, late_miss: i32) -> serde_json::Value {
    json!({
        "early_pgreat": early_pgreat, "late_pgreat": 0,
        "early_great": early_great, "late_great": 0,
        "early_good": 0, "late_good": 0,
        "early_bad": 0, "late_bad": 0,
        "early_poor": 0, "late_poor": 0,
        "early_miss": 0, "late_miss": late_miss
    })
}

#[test]
fn account_and_song_list_responses_keep_the_original_shape() {
    let account = model::VisibleAccount {
        id: UserId::new(4),
        name: UserName::new("player".into()),
    };
    assert_eq!(
        json!({"id": 4, "name": "player"}),
        to_value(schema::account::VisibleAccountResponse::from(account)).unwrap()
    );

    let song = model::SongFormat {
        title: "title".into(),
        notes: 123,
        md5: "md5".parse().unwrap(),
        sha256: "sha256".parse().unwrap(),
    };
    assert_eq!(
        json!({"title": "title", "notes": 123, "md5": "md5", "sha256": "sha256"}),
        to_value(schema::song::SongListItem::from(song)).unwrap()
    );
}

#[test]
fn score_and_detail_responses_preserve_nested_snapshots_and_dates() {
    let score = Score {
        clear: ClearType::Unknown,
        updated_at: UpdatedAt::from_timestamp(123456),
        judge: Judge {
            early_pgreat: 12,
            late_miss: 3,
            ..Default::default()
        },
        log: SnapShots::create_by_snaps(vec![
            SnapShot::from_data(6, 123, 45, 6, 123456, 7),
            SnapShot::from_data(4, 100, 25, 9, 123400, 6),
        ]),
        ..Default::default()
    };
    assert_eq!(
        json!({
            "clear": "Unknown", "updated_at": "1970-01-02T10:17:36Z",
            "judge": judge_json(12, 0, 3), "score": 0, "max_combo": 0,
            "play_count": 0, "clear_count": 0, "min_bp": -1,
            "log": [
                {"clear_type": "Easy", "score": 100, "max_combo": 25, "min_bp": 9,
                 "updated_at": "1970-01-02T10:16:40Z", "upload_id": 6},
                {"clear_type": "Hard", "score": 123, "max_combo": 45, "min_bp": 6,
                 "updated_at": "1970-01-02T10:17:36Z", "upload_id": 7}
            ]
        }),
        to_value(schema::score::ScoreResponse::from(score)).unwrap()
    );
    let fractional_score = Score {
        updated_at: serde_json::from_value(json!("1970-01-01T00:00:00.123456789Z")).unwrap(),
        ..Default::default()
    };
    assert_eq!(
        to_value(schema::score::ScoreResponse::from(fractional_score)).unwrap()["updated_at"],
        "1970-01-01T00:00:00.123456789Z"
    );

    let detail_json = json!({
        "max_combo": 45,
        "score": {"current": 123, "before": 100, "updated_at": "2020-01-01T00:00:00Z"},
        "min_bp": {"current": 6, "before": 9, "updated_at": "2020-01-02T00:00:00Z"},
        "clear_type": {"current": 6, "before": 4, "updated_at": "2020-01-03T00:00:00Z"},
        "updated_at": "2020-01-04T00:00:00Z",
        "updated_at_before_period": "2020-01-01T00:00:00Z",
        "play_count": 3
    });
    let detail: model::ScoreDetail = serde_json::from_value(detail_json.clone()).unwrap();
    let response = model::DetailResponse {
        user_id: UserId::new(4),
        user_name: "player".into(),
        score: DetailScore(HashMap::from([
            ("md5".parse().unwrap(), detail.clone()),
            ("empty".parse().unwrap(), model::ScoreDetail::default()),
        ])),
    };
    assert_eq!(
        json!({
            "user_id": 4, "user_name": "player",
            "score": {
                "md5": detail_json,
                "empty": {
                    "max_combo": 0, "score": null, "min_bp": null, "clear_type": null,
                    "updated_at": "1970-01-01T00:00:00Z",
                    "updated_at_before_period": "1970-01-01T00:00:00Z", "play_count": 0
                }
            }
        }),
        to_value(schema::score::DetailResponse::from(response)).unwrap()
    );

    let existing = to_value(schema::score::ScoreDetail::new(detail)).unwrap();
    assert_eq!(existing["updated_at"], "2020-01-04T00:00:00+00:00");
    assert_eq!(existing["score"]["updated_at"], "2020-01-01T00:00:00+00:00");
}

#[test]
fn status_responses_preserve_stats_dates_and_nested_judges() {
    let judge = TotalJudge::new(Judge {
        early_great: 17,
        ..Default::default()
    });
    let stat = PlayerStat::new(
        PlayCount::new(8),
        PlayCount::new(4),
        PlayTime::new(60),
        UpdatedAt::from_timestamp(3),
        judge.clone(),
    );
    let stats = PlayerStats::new(vec![stat.clone()]);
    let stat_json = json!({
        "play_count": 8, "clear_count": 4, "play_time": 60,
        "date": "1970-01-01T00:00:03Z", "total_judge": judge_json(0, 17, 0)
    });
    assert_eq!(
        json!({"log": [stat_json.clone()]}),
        to_value(schema::status::PlayerStatsResponse::from(stats)).unwrap()
    );

    let diff = PlayerStatDiff::new(
        UpdatedAt::from_timestamp(1),
        UpdatedAt::from_timestamp(2),
        PlayCount::new(8),
        PlayCount::new(4),
        PlayTime::new(60),
        judge,
    );
    let upload = ScoreUpload::with_stats(
        UploadId(7),
        UploadAt(chrono::DateTime::from_timestamp(4, 0).unwrap()),
        12,
        diff.clone(),
        stat,
    );
    assert_eq!(
        json!({
            "upload_id": 7, "upload_at": "1970-01-01T00:00:04Z", "song_count": 12,
            "stats": {
                "before_date": "1970-01-01T00:00:01Z",
                "after_date": "1970-01-01T00:00:02Z",
                "play_count": 8, "clear_count": 4, "play_time": 60,
                "total_judge": judge_json(0, 17, 0)
            },
            "total_stats": stat_json
        }),
        to_value(schema::status::ScoreUploadResponse::from(upload)).unwrap()
    );
    assert_eq!(
        to_value(schema::score::PlayerStatDiff::new(diff)).unwrap()["before_date"],
        "1970-01-01T00:00:01+00:00"
    );
}

#[test]
fn table_responses_preserve_order_optional_fields_and_long_titles() {
    let table = model::TableFormat {
        name: "table".into(),
        id: 2,
        level_list: vec!["★2".into(), "★1".into()],
        levels: HashMap::from([("★2".into(), vec!["md5".into()])]),
    };
    assert_eq!(
        json!({"name": "table", "id": 2, "level_list": ["★2", "★1"], "levels": {"★2": ["md5"]}}),
        to_value(schema::table::TableResponse::from(table)).unwrap()
    );

    let model_table = model::Table::make(
        model::TableId::new(2),
        "table",
        "★",
        model::TableLevels::make(vec![]),
    );
    let header = model::CustomTableHeader::from(&model_table).set_name("recommend".into());
    assert_eq!(
        json!({"name": "recommend", "data_url": "score.json", "symbol": "★", "level_order": []}),
        to_value(schema::table::CustomTableHeaderResponse::from(header)).unwrap()
    );

    for artist in [None, Some(String::new())] {
        let chart = model::Chart::new(
            "x".repeat(300),
            artist,
            "md5".parse().unwrap(),
            "★1".into(),
            Some("https://example.com".into()),
            None,
            Some(String::new()),
        );
        assert_eq!(
            to_value(&chart).unwrap(),
            to_value(schema::table::ChartResponse::from(&chart)).unwrap()
        );
    }
}
