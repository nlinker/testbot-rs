use std::path::PathBuf;

/// Path of an output file inside the bot's bwapi-data folder. BWAPI
/// loads the bot's ai dll relative to the working directory, so by the
/// time the bot runs the cwd is the bot's folder - output goes next to
/// the bot's own bwapi-data, like Microwave's config paths.
pub fn data_path(name: &str) -> PathBuf {
    PathBuf::from("bwapi-data").join(name)
}
