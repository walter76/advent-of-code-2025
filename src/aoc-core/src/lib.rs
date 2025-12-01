use std::{io, time::Duration};

use thiserror::Error;
use ureq::Agent;

/// Errors related to input processing of puzzle input.
#[derive(Error, Debug)]
pub enum InputError {
    /// There was an I/O error while opening the input file.
    #[error("There was an I/O error while opening the input file '{1}'.")]
    OpenInputFile(#[source] io::Error, String),

    /// The environment variable `AOC_SESSION_COOKIE` is not set.
    /// This is required to download puzzle input.
    /// You can set it by running `export AOC_SESSION_COOKIE=your_cookie`.
    /// You can find your session cookie by logging into adventofcode.com and looking at the cookie in your browser.
    #[error("The environment variable 'AOC_SESSION_COOKIE' is not set. This is required to download puzzle input. You can set it by running 'export AOC_SESSION_COOKIE=your_cookie'. You can find your session cookie by logging into adventofcode.com and looking at the cookie in your browser.")]
    AocSessionCookieEnvVarNotSet,

    /// There was an error while downloading the input for the puzzle of day `day` of year `year`.
    #[error("There was an error while downloading the input for the puzzle of day {1} of year {2}.")]
    DownloadInput(#[source] ureq::Error, u32, u32),

    /// There was an I/O error while reading the input body.
    #[error("There was an I/O error while reading the input body.")]
    ReadInputBody(#[source] ureq::Error),

    /// There was an I/O error while creating the data directory `dir`.
    #[error("There was an I/O error while creating the data directory '{1}'.")]
    CreateDataDir(#[source] io::Error, String),
}

const INPUT_FILENAME: &str = r"input.txt";
const AOC_DATA_SUBDIR: &str = r"aoc";

/// Get the input for the puzzle of day `day` of year `year`.
/// If the input is cached locally, it will be read from the cache.
/// Otherwise, it will be downloaded from the Advent of Code website and cached locally.
/// 
/// # Arguments
/// 
/// - `year` - The year of the puzzle.
/// - `day` - The day of the puzzle.
/// 
/// # Returns
/// 
/// - `Ok(String)` - The input for the puzzle.
/// - `Err(InputError)` - An error occurred while getting the input.
pub fn get_input(year: u32, day: u32) -> Result<String, InputError> {
    let data_dir = provision_data_dir(year, day)?;
    let input_file = data_dir.join(INPUT_FILENAME);

    if input_file.exists() {
        println!("Reading input for day {} of year {} from cache.", day, year);

        Ok(std::fs::read_to_string(&input_file)
            .map_err(|e| InputError::OpenInputFile(e, input_file.to_string_lossy().to_string()))?)
    } else {
        println!("Downloading input for day {} of year {}.", day, year);

        let input_body = download_input(year, day)?;

        println!("Caching input for day {} of year {}.", day, year);

        std::fs::write(&input_file, &input_body)
            .map_err(|e| InputError::OpenInputFile(e, input_file.to_string_lossy().to_string()))?;

        Ok(input_body)
    }
}

fn provision_data_dir(year: u32, day: u32) -> Result<std::path::PathBuf, InputError> {
    let mut data_dir = dirs::data_dir().expect("Data directory not found");

    data_dir.push(AOC_DATA_SUBDIR);
    data_dir.push(year.to_string());
    data_dir.push(format!("day_{:02}", day));

    if !data_dir.exists() {
        std::fs::create_dir_all(&data_dir)
            .map_err(|e| InputError::CreateDataDir(e, data_dir.to_string_lossy().to_string()))?;
    }

    Ok(data_dir)
}

fn download_input(year: u32, day: u32) -> Result<String, InputError> {
    let aoc_input_url = aoc_input_url(year, day);
    let aoc_session_cookie = aoc_session_cookie()?;

    let agent_config = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(5)))
        .build();

    let agent: Agent = agent_config.into();

    let input_body = agent
        .get(&aoc_input_url)
        .header("Cookie", &aoc_session_cookie)
        .call()
        .map_err(|e| InputError::DownloadInput(e, day, year))?
        .body_mut()
        .read_to_string()
        .map_err(InputError::ReadInputBody)?;

    Ok(input_body)
}

fn aoc_input_url(year: u32, day: u32) -> String {
    format!("https://adventofcode.com/{}/day/{}/input", year, day)
}

const AOC_SESSION_COOKIE_ENV_VAR: &str = "AOC_SESSION_COOKIE";
const SESSION_COOKIE_FILENAME: &str = "session.cookie";

fn aoc_session_cookie() -> Result<String, InputError> {
    match std::env::var(AOC_SESSION_COOKIE_ENV_VAR) {
        Ok(cookie) => Ok(format!("session={}", cookie)),
        Err(_) => {
            let mut aoc_session_cookie_filepath = dirs::data_dir().expect("Data directory not found");
            aoc_session_cookie_filepath.push(AOC_DATA_SUBDIR);
            aoc_session_cookie_filepath.push(SESSION_COOKIE_FILENAME);

            match std::fs::read_to_string(&aoc_session_cookie_filepath) {
                Ok(cookie) => Ok(format!("session={}", cookie.trim())),
                Err(_) => Err(InputError::AocSessionCookieEnvVarNotSet),
            }
        }
    }
}
