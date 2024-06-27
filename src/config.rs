use crate::prelude::*;

const CONFIG_FILE_NAME:  &'static str = "tek.toml";
const PROJECT_FILE_NAME: &'static str = "project.toml";

pub fn create_dirs (xdg: &microxdg::XdgApp) -> Result<(), Box<dyn Error>> {
    use std::{path::Path,fs::{File,create_dir_all}};
    let config_dir = xdg.app_config()?;
    if !Path::new(&config_dir).exists() {
        println!("Creating {config_dir:?}");
        create_dir_all(&config_dir)?;
    }
    let config_path = config_dir.join(CONFIG_FILE_NAME);
    if !Path::new(&config_path).exists() {
        println!("Creating {config_path:?}");
        File::create_new(&config_path)?;
    }
    let data_dir = xdg.app_data()?;
    if !Path::new(&data_dir).exists() {
        println!("Creating {data_dir:?}");
        create_dir_all(&data_dir)?;
    }
    let project_path = data_dir.join(PROJECT_FILE_NAME);
    if !Path::new(&project_path).exists() {
        println!("Creating {project_path:?}");
        File::create_new(&project_path)?;
    }
    Ok(())
}
