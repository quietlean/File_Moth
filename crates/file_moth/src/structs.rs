use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub general: General,
    pub project: Project,
    pub settings: Settings,
}

#[derive(Debug, Deserialize, Clone)]
pub struct General {
    pub amount: i64,
    pub daytime: Vec<i64>,
    pub weekday: Vec<i64>,
    pub monthday: Vec<i64>
}

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct Settings {
    pub notifications: i64,
    pub manual_input: i64
}

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct Project {
    pub name: Vec<String>,
    pub origin: Vec<String>,
    //destination: Vec<Vec<String>>,
    pub destination: Vec<Vec<Vec<String>>>,
    pub daemon: Vec<i64>
}
