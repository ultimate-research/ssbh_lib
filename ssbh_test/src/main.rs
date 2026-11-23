use clap::Parser;
use rayon::prelude::*;
use ssbh_data::{
    anim_data::AnimData, hlpb_data::HlpbData, matl_data::MatlData, mesh_data::MeshData,
    modl_data::ModlData, skel_data::SkelData,
};
use ssbh_lib::{
    ReadSsbhError,
    formats::{
        adj::Adj, anim::Anim, hlpb::Hlpb, matl::Matl, mesh::Mesh, meshex::MeshEx, modl::Modl,
        skel::Skel,
    },
};
use std::{any::type_name, io::Cursor, path::Path};

/// Test read/write for all files recursively in a game dump.
#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    /// The root folder of the game dump
    root_folder: String,
    /// Test conversions from ssbh_lib to and from ssbh_data
    #[arg(long)]
    ssbh_data: bool,
}

// TODO: add an option to toggle different file types.
fn main() {
    let cli = Cli::parse();

    let folder = Path::new(&cli.root_folder);
    let start = std::time::Instant::now();

    let patterns = ["*.{numatb,numdlb,numshb,nusktb,nurpdb,nufxlb,nuanmb,nuhlpb,nushdb}"];
    globwalk::GlobWalkerBuilder::from_patterns(folder, &patterns)
        .build()
        .unwrap()
        .filter_map(|p| p.ok())
        .par_bridge()
        .for_each(|path| {
            check_read_write_ssbh(path.path());
        });

    globwalk::GlobWalkerBuilder::from_patterns(folder, &["*.numshexb"])
        .build()
        .unwrap()
        .filter_map(|p| p.ok())
        .par_bridge()
        .for_each(|path| {
            check_read_write_meshex(path.path());
        });

    globwalk::GlobWalkerBuilder::from_patterns(folder, &["*.adjb"])
        .build()
        .unwrap()
        .filter_map(|p| p.ok())
        .par_bridge()
        .for_each(|path| {
            check_read_write_adj(path.path());
        });

    if cli.ssbh_data {
        // TODO: check Adj and MeshEx
        check_ssbh_lib_data_conversions::<Anim, AnimData, _>(folder, "*.nuanmb", |p| {
            Anim::from_file(p)
        });
        check_ssbh_lib_data_conversions::<Hlpb, HlpbData, _>(folder, "*.nuhlpb", |p| {
            Hlpb::from_file(p)
        });
        check_ssbh_lib_data_conversions::<Matl, MatlData, _>(folder, "*.numatb", |p| {
            Matl::from_file(p)
        });
        check_ssbh_lib_data_conversions::<Mesh, MeshData, _>(folder, "*.numshb", |p| {
            Mesh::from_file(p)
        });
        check_ssbh_lib_data_conversions::<Modl, ModlData, _>(folder, "*.numdlb", |p| {
            Modl::from_file(p)
        });
        // TODO: test Shdr and ShdrData
        check_ssbh_lib_data_conversions::<Skel, SkelData, _>(folder, "*.nusktb", |p| {
            Skel::from_file(p)
        });
    }
    println!("Finished in {:?}", start.elapsed());
}

fn check_ssbh_lib_data_conversions<TLib, TData, F>(folder: &Path, pattern: &str, read_t: F)
where
    F: Fn(&Path) -> Result<TLib, ReadSsbhError> + Sync,
    TLib: PartialEq,
    for<'a> TLib: TryFrom<&'a TData>,
    for<'a> TData: TryFrom<&'a TLib>,
    for<'a> <TLib as TryFrom<&'a TData>>::Error: std::fmt::Display,
    for<'a> <TData as TryFrom<&'a TLib>>::Error: std::fmt::Display,
{
    globwalk::GlobWalkerBuilder::from_patterns(folder, &[pattern])
        .build()
        .unwrap()
        .filter_map(|p| p.ok())
        .par_bridge()
        .for_each(|path| {
            let path = path.path();
            match read_t(path) {
                Ok(skel) => match TData::try_from(&skel) {
                    Ok(data) => match TLib::try_from(&data) {
                        Ok(new_skel) => {
                            // Assume no NaNs.
                            if new_skel != skel {
                                println!(
                                    "{} <-> {} not 1:1 for {path:?}",
                                    type_name::<TLib>(),
                                    type_name::<TData>()
                                );
                            }
                        }
                        Err(e) => println!("Error converting from ssbh_data to ssbh_lib: {e}"),
                    },
                    Err(e) => println!("Error converting from ssbh_lib to ssbh_data: {e}"),
                },
                Err(e) => println!("Error reading {path:?}: {e}"),
            }
        });
}

fn check_read_write_ssbh(path: &Path) {
    let before = std::fs::read(path).unwrap();
    match ssbh_lib::SsbhFile::read(&mut Cursor::new(&before)) {
        Ok(ssbh) => {
            // Check any supported file for 1:1 read/write.
            let mut writer = Cursor::new(Vec::new());
            ssbh.write(&mut writer).unwrap();
            if before != writer.into_inner() {
                println!("Read/write not 1:1 for {path:?}");
            }
        }
        Err(e) => {
            println!("Error reading {path:?}: {e}");
        }
    }
}

fn check_read_write_meshex(path: &Path) {
    let before = std::fs::read(path).unwrap();
    match MeshEx::read(&mut Cursor::new(&before)) {
        Ok(data) => {
            // Check any supported file for 1:1 read/write.
            let mut writer = Cursor::new(Vec::new());
            data.write(&mut writer).unwrap();
            if before != writer.into_inner() {
                println!("Read/write not 1:1 for {path:?}");
            }
        }
        Err(e) => {
            println!("Error reading {path:?}: {e}");
        }
    }
}

fn check_read_write_adj(path: &Path) {
    let before = std::fs::read(path).unwrap();
    match Adj::read(&mut Cursor::new(&before)) {
        Ok(data) => {
            // Check any supported file for 1:1 read/write.
            let mut writer = Cursor::new(Vec::new());
            data.write(&mut writer).unwrap();
            if before != writer.into_inner() {
                println!("Read/write not 1:1 for {path:?}");
            }
        }
        Err(e) => {
            println!("Error reading {path:?}: {e}");
        }
    }
}
