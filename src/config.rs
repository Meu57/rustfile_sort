use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use figment::{providers::{Env, Format, Serialized ,Toml},Figment};
use crate::error::AppResult;
#[derive(Parser, Debug)]
#[command(name = env!("CARGO_PKG_NAME"), version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
    
    #[arg(long, global = true)]
    pub config: Option<PathBuf>,

    
}
 // rustfile_sort organize --source /path/to/source --dest /path/to/dest --dry-run
#[derive(Subcommand, Debug)]
pub enum Command {
    Organize(Settings),
    Init,
}

#[derive(Parser,Debug,Serialize,Deserialize, Default, Clone)]
pub struct Settings {
    #[arg(long, env = "RFS_SOURCE")]
    pub source: Option<PathBuf>,
    
    #[arg(long, env = "RFS_DEST")]
    pub dest: Option<PathBuf>,

    #[arg(long, env = "RFS_DRY_RUN")]
    pub dry_run: Option<bool>,
}



pub fn load_config(cli_args: &Cli)->AppResult<Settings>{

    let mut figment = Figment::new();

    figment = figment.merge(Toml::file("rustfile_sort.toml").nested());

    // Personal Locker addresss/rustfile_sort/.toml

    if let Some(config_path) = dirs::config_dir().map(|p| p.join("rustfile_sort/config.toml")){
        if config_path.exists(){
        figment = figment.merge(Toml::file(config_path).nested());
        }
    }

    if let Some(config_path) =  &cli_args.config {

        figment = figment.merge(Toml::file(config_path).nested());
     
    }

    figment = figment.merge(Env::prefixed("RFS_"));


    if let Command::Organize(settings) =  &cli_args.command {

        figment = figment.merge(Serialized::defaults(settings.clone()));
     
    }

    let my_setting:Settings = figment.extract()?;

    
    Ok(my_setting)

     

     
}