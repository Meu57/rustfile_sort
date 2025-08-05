use thiserror::Error;
use std::path::PathBuf;
#[derive(Debug,Error)]
pub enum AppError{
    #[error("[-] Configuration Error: {0}")]
    
    Config(#[from] figment::Error),

    //Future error variants will be add here

}

pub type AppResult<T> = Result<T,AppError>;

