use crate::*;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Scores(HashMap<ScoreId, Score>);

impl Scores {
    pub fn create_by_map(scores: HashMap<ScoreId, Score>) -> Self {
        Scores(scores)
    }
    pub fn count(&self) -> usize {
        self.0.len()
    }
    pub fn get(&self, song_id: &ScoreId) -> Option<&Score> {
        self.0.get(song_id)
    }
    pub fn get_map(&self) -> &HashMap<ScoreId, Score> {
        &self.0
    }
    pub fn remove(&mut self, song_id: &ScoreId) -> Option<Score> {
        self.0.remove(song_id)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DetailResponse {
    user_id: UserId,
    user_name: String,
    score: DetailScore,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetailScore(pub HashMap<HashMd5, ScoreDetail>);

impl DetailScore {
    pub fn new(tables: &Tables, songs: &Songs, mut scores: Scores, period: &SnapPeriod) -> Self {
        Self(
            tables
                .get_charts()
                .filter_map(|chart| {
                    let score_id = songs
                        .song(chart)
                        .map(|song| song.song_id())
                        .unwrap_or_default();
                    scores.remove(&score_id).and_then(|score| {
                        score
                            .make_detail(period)
                            .map(|detail| (chart.md5().clone(), detail))
                    })
                })
                .collect(),
        )
    }

    pub fn new_by_upload_id(songs: &Songs, scores: Scores, upload_id: &UploadId) -> Self {
        Self(
            scores
                .0
                .into_iter()
                .filter_map(|(score_id, score)| {
                    if score_id.mode() != PlayMode::default() {
                        return None;
                    }
                    let md5 = songs.get_md5(&score_id.sha256())?;
                    score
                        .make_detail_by_upload_id(upload_id)
                        .map(|detail| (md5.clone(), detail))
                })
                .collect(),
        )
    }
}

impl DetailResponse {
    pub fn new(
        tables: &Tables,
        songs: &Songs,
        scores: Scores,
        period: &SnapPeriod,
        account: &Account,
    ) -> Self {
        Self {
            user_id: account.user_id(),
            user_name: account.user_name(),
            score: DetailScore::new(tables, songs, scores, period),
        }
    }
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[allow(unused)]
pub struct DetailQuery {
    pub user_id: UserId,
    #[serde(flatten)]
    pub period: SnapPeriod,
    #[serde(default)]
    pub play_mode: PlayMode,
}

#[cfg(test)]
mod test {
    use super::*;
    use chrono::DateTime;
    use std::str::FromStr;

    #[test]
    fn new_by_upload_id_includes_songs_outside_tables() {
        let md5 = HashMd5::from_str("md5").unwrap();
        let sha256 = HashSha256::from_str("sha256").unwrap();
        let upload_id = UploadId(7);
        let mut songs = SongsBuilder::default();
        songs.push(
            md5.clone(),
            sha256.clone(),
            Title::new("title".to_string()),
            Artist::new("artist".to_string()),
            1,
            IncludeFeatures::from(0),
        );
        let scores = Scores::create_by_map(HashMap::from([(
            ScoreId::new(sha256, PlayMode::default()),
            Score::default().with_log(SnapShots::create_by_snaps(vec![SnapShot::from_data(
                1,
                2,
                3,
                4,
                5,
                upload_id.0,
            )])),
        )]));

        let details = DetailScore::new_by_upload_id(&songs.build(), scores, &upload_id);

        assert!(details.0.contains_key(&md5));
    }

    #[test]
    fn detail_query() {
        let json = r#"{
          "since": "2025-03-14T00:00:00Z",
          "until": "2025-03-16T00:00:00Z",
          "user_id": 9
        }"#;
        let q: DetailQuery = serde_json::from_str(json).unwrap();
        assert_eq!(
            q,
            DetailQuery {
                user_id: UserId::new(9),
                period: SnapPeriod {
                    since: DateTime::parse_from_rfc3339("2025-03-14T00:00:00+00:00")
                        .unwrap()
                        .into(),
                    until: DateTime::parse_from_rfc3339("2025-03-16T00:00:00+00:00")
                        .unwrap()
                        .into(),
                },
                play_mode: PlayMode::from(0)
            }
        );

        let json = r#"{
          "user_id": 9
        }"#;
        let q: DetailQuery = serde_json::from_str(json).unwrap();
        assert_eq!(
            q,
            DetailQuery {
                user_id: UserId::new(9),
                period: SnapPeriod::default(),
                play_mode: PlayMode::from(0)
            }
        );
    }
}
