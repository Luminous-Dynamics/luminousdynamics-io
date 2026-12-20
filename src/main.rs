mod app;
mod components;
mod content;
mod pages;

use leptos::prelude::LeptosOptions;
use leptos_static::{add_404, generate_static_files_list, StaticRouteGenerator};
use std::path::{Path, PathBuf};
use std::{fs, io};

fn copy_dir_all(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = destination.join(entry.file_name());
        if kind.is_dir() {
            copy_dir_all(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = LeptosOptions::builder()
        .output_name("luminousdynamics")
        .site_root("dist")
        .not_found_path("404")
        .build();

    let app = {
        let options = options.clone();
        move || app::shell(options.clone())
    };

    let mut routes = generate_static_files_list(app.clone(), || ())
        .await
        .map_err(|error| format!("could not discover static routes: {error}"))?;
    add_404(&mut routes, &options);

    StaticRouteGenerator::new(&routes, app, || ())
        .generate(&options)
        .await;

    let static_source = PathBuf::from("static");
    let output_root = PathBuf::from(&*options.site_root);
    if static_source.exists() {
        copy_dir_all(&static_source, &output_root)?;
    }

    println!(
        "Generated {} static routes into {}",
        routes.len(),
        output_root.display()
    );
    Ok(())
}
