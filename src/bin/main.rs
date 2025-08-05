use clap::Parser;
use rustfile_sort::{config::*, error::{AppError, AppResult}};

fn main() -> AppResult<()>{


    let cli = Cli::parse();  
    match &cli.command  {
        
        Command::Organize(_)=>{
        let settings = match load_config(&cli){

            Ok(loaded_settings) => {

                println!("loaded Settings: {:?}", loaded_settings);
                println!("File organization logic will be implemented here in the next video!");
            },

            Err(e) => {

                eprintln!("{}",e);
            }
        };

        

        },

        Command::Init=>{
            println!("Init Command logic will be implemented here in the next video!");

        }
    }
    Ok(())
}