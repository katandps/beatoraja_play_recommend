use anyhow::Result;
use model::{DetailQuery, DetailScore, ScoreId, SongLogQuery, SongMyLogQuery};
use repository::{
    AccountByUserId, AllSongData, GetTables, ResetScore, ScoreByAccountAndSha256,
    ScoreUploadInfoSource, ScoresByAccount, ScoresByUpload, SongDataForTables,
};
use schema::{
    score::{DetailResponse, ScoreResponse, ScoreUploadInfo},
    song::SongResponse,
};
use session::Claims;
use std::collections::HashSet;

use crate::Response;

macro_rules! log_duration {
    ($name:expr, $x:expr) => {{
        let start = std::time::Instant::now();
        let result = $x;
        let end = start.elapsed();
        log::info!("{} {}ms", stringify!($name), end.as_millis());
        result
    }};
}

pub async fn list<C: ScoresByAccount + SongDataForTables + AccountByUserId, T: GetTables>(
    mut repos: C,
    tables: T,
    query: DetailQuery,
) -> Result<crate::Response<DetailResponse>> {
    let tables = tables.get().await;
    let account = repos.user(query.user_id).await?;
    let songs = repos.song_data(&tables.tables).await?;
    let scores = log_duration!(GetScores, repos.score(&account).await.unwrap());
    Ok(Response::Ok {
        tag: None,
        body: model::DetailResponse::new(&tables.tables, &songs, scores, &query.period, &account)
            .into(),
    })
}

pub async fn log<C: ScoreByAccountAndSha256 + AccountByUserId>(
    mut repos: C,
    query: SongLogQuery,
) -> Result<Response<ScoreResponse>> {
    let account = repos.user(query.user_id).await?;
    let score_id = ScoreId::new(query.sha256, query.play_mode);
    log::info!("account: {:?}, score_id: {:?}", account, score_id);
    let score_with_log = repos.score_with_log(&account, &score_id).await.unwrap();
    log::debug!("log: {:?}", score_with_log);
    Ok(Response::Ok {
        tag: None,
        body: score_with_log.into(),
    })
}

pub async fn my_log<C: ScoreByAccountAndSha256 + AccountByUserId>(
    mut repos: C,
    claims: Claims,
    query: SongMyLogQuery,
) -> Result<Response<ScoreResponse>> {
    let account = repos.user(claims.user_id).await?;
    let score_id = ScoreId::new(query.sha256, query.play_mode);
    log::info!("account: {:?}, score_id: {:?}", account, score_id);
    let score_with_log = repos.score_with_log(&account, &score_id).await.unwrap();
    log::debug!("log: {:?}", score_with_log);
    Ok(Response::Ok {
        tag: None,
        body: score_with_log.into(),
    })
}

pub async fn reset_all<R: ResetScore + AccountByUserId>(
    mut repository: R,
    claims: Claims,
) -> Result<Response<()>> {
    let account = repository.user(claims.user_id).await?;
    repository.reset_score(&account).await?;
    Ok(Response::Ok {
        tag: None,
        body: (),
    })
}

pub async fn upload_info<
    C: ScoreUploadInfoSource + AllSongData + AccountByUserId + ScoresByUpload,
    T: GetTables,
>(
    upload_id: i32,
    mut repository: C,
    tables: T,
    claims: Claims,
) -> Result<Response<ScoreUploadInfo>> {
    let tables = tables.get().await;
    let account = repository.user(claims.user_id).await?;
    let songs = repository.song_data().await?;
    let upload_id = model::UploadId(upload_id);
    let scores = repository.score(&account, &upload_id).await?;
    let registered_md5s = tables
        .tables
        .get_charts()
        .map(|chart| chart.md5().clone())
        .collect::<HashSet<_>>();
    let unregistered_songs = unregistered_songs(&songs, &scores, &registered_md5s);

    let upload_info = repository
        .score_upload_info_source(account, upload_id.clone())
        .await?;
    Ok(Response::Ok {
        tag: None,
        body: ScoreUploadInfo::new(
            upload_info,
            DetailScore::new_by_upload_id(&songs, scores, &upload_id),
            unregistered_songs,
        ),
    })
}

fn unregistered_songs(
    songs: &model::Songs,
    scores: &model::Scores,
    registered_md5s: &HashSet<model::HashMd5>,
) -> Vec<SongResponse> {
    scores
        .get_map()
        .keys()
        .filter(|score_id| score_id.mode() == model::PlayMode::default())
        .filter_map(|score_id| songs.song_by_sha256(&score_id.sha256()))
        .filter(|song| !registered_md5s.contains(song.get_md5()))
        .map(SongResponse::from_song)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::{
        Artist, HashSha256, IncludeFeatures, PlayMode, Score, ScoreId, Scores, SongsBuilder,
    };
    use std::str::FromStr;

    #[test]
    fn unregistered_songs_include_only_upload_songs_missing_from_tables() {
        let registered_md5 = model::HashMd5::from_str("registered-md5").unwrap();
        let unregistered_md5 = model::HashMd5::from_str("unregistered-md5").unwrap();
        let charge_md5 = "charge-md5".parse().unwrap();
        let registered_sha256 = HashSha256::from_str("registered-sha256").unwrap();
        let unregistered_sha256 = HashSha256::from_str("unregistered-sha256").unwrap();
        let charge_sha256 = HashSha256::from_str("charge-sha256").unwrap();
        let mut builder = SongsBuilder::default();
        for (md5, sha256) in [
            (registered_md5.clone(), registered_sha256.clone()),
            (unregistered_md5.clone(), unregistered_sha256.clone()),
            (charge_md5, charge_sha256.clone()),
        ] {
            builder.push(
                md5,
                sha256,
                model::Title::new("title".to_string()),
                Artist::new("artist".to_string()),
                1,
                IncludeFeatures::from(0),
            );
        }
        let songs = builder.build();
        let scores = Scores::create_by_map(std::collections::HashMap::from([
            (
                ScoreId::new(registered_sha256, PlayMode::default()),
                Score::default(),
            ),
            (
                ScoreId::new(unregistered_sha256, PlayMode::default()),
                Score::default(),
            ),
            (
                ScoreId::new(charge_sha256, PlayMode::from(1)),
                Score::default(),
            ),
        ]));
        let registered_md5s = HashSet::from([registered_md5]);

        let result = unregistered_songs(&songs, &scores, &registered_md5s);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].md5, unregistered_md5.to_string());
    }
}
