use crate::Response;
use anyhow::Result;
use repository::{AccountByUserId, StatsByDays, UploadsByDays};
use schema::status::{PlayerStatsResponse, ScoreUploadResponse};
use session::Claims;

pub async fn by_user<C: AccountByUserId + StatsByDays>(
    mut repos: C,
    claims: Claims,
) -> Result<Response<PlayerStatsResponse>> {
    let account = repos.user(claims.user_id).await?;
    let stats = repos.stats(&account).await?;
    Ok(Response::Ok {
        tag: None,
        body: stats.into(),
    })
}

pub async fn by_user_uploads<C: AccountByUserId + UploadsByDays>(
    mut repos: C,
    claims: Claims,
) -> Result<Response<Vec<ScoreUploadResponse>>> {
    let account = repos.user(claims.user_id).await?;
    let uploads = repos.uploads(&account).await?;
    Ok(Response::Ok {
        tag: None,
        body: uploads.into_iter().map(ScoreUploadResponse::from).collect(),
    })
}
