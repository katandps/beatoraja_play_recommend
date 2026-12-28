use schemars::JsonSchema;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize, JsonSchema)]
pub struct TableResponse {
    name: String,
    id: i64,
    level_list: Vec<String>,
    levels: HashMap<String, Vec<String>>,
}

impl From<model::TableFormat> for TableResponse {
    fn from(table: model::TableFormat) -> Self {
        Self {
            name: table.name,
            id: table.id,
            level_list: table.level_list,
            levels: table.levels,
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct CustomTableHeaderResponse {
    name: String,
    data_url: String,
    symbol: String,
    level_order: Vec<String>,
}

impl From<model::CustomTableHeader> for CustomTableHeaderResponse {
    fn from(header: model::CustomTableHeader) -> Self {
        Self {
            name: header.name,
            data_url: header.data_url,
            symbol: header.symbol,
            level_order: header.level_order,
        }
    }
}

#[derive(Serialize, JsonSchema)]
pub struct ChartResponse {
    title: String,
    artist: Option<String>,
    md5: String,
    level: String,
    url: Option<String>,
    url_diff: Option<String>,
    comment: Option<String>,
}

impl From<&model::Chart> for ChartResponse {
    fn from(chart: &model::Chart) -> Self {
        Self {
            title: chart.title_text().to_owned(),
            artist: chart.artist_option().map(str::to_owned),
            md5: chart.md5().to_string(),
            level: chart.level_label().to_owned(),
            url: chart.url().map(str::to_owned),
            url_diff: chart.url_diff().map(str::to_owned),
            comment: chart.comment().map(str::to_owned),
        }
    }
}
