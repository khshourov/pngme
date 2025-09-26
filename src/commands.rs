use crate::Result;
use crate::args::{Commands, DecodeArgs, EncodeArgs, PrintArgs, RemoveArgs};
use crate::chunk::Chunk;
use crate::chunk_type::ChunkType;
use crate::png::Png;
use anyhow::anyhow;
use std::fs;

pub fn handle_command(command: &Commands) -> Result<()> {
    match command {
        Commands::Encode(args) => encode(args),
        Commands::Decode(args) => decode(args),
        Commands::Remove(args) => remove(args),
        Commands::Print(args) => print(args),
    }
}

fn encode(args: &EncodeArgs) -> Result<()> {
    let chunk_type_bytes: [u8; 4] = args.chunk_type.as_bytes().try_into()?;
    let chunk_type = ChunkType::try_from(chunk_type_bytes)?;
    if !chunk_type.is_valid() {
        return Err(anyhow!("invalid chunk-type").into());
    }
    let chunk = Chunk::new(chunk_type, args.message.clone().into_bytes());

    let bytes = fs::read(&args.file_path)?;
    let mut png = Png::try_from(bytes.as_ref())?;

    png.append_chunk(chunk);

    let output_file = match &args.output_file {
        Some(path) => path.clone(),
        None => args.file_path.clone(),
    };

    fs::write(output_file, png.as_bytes())?;

    Ok(())
}

fn decode(args: &DecodeArgs) -> Result<()> {
    let bytes = fs::read(&args.file_path)?;
    let png = Png::try_from(bytes.as_ref())?;

    let Some(chunk) = png.chunk_by_type(&args.chunk_type) else {
        return Err(anyhow!("no chunk found for {}", args.chunk_type).into());
    };

    let data = chunk.data_as_string()?;
    println!("{data}");

    Ok(())
}

fn remove(args: &RemoveArgs) -> Result<()> {
    let bytes = fs::read(&args.file_path)?;
    let mut png = Png::try_from(bytes.as_ref())?;

    let Ok(_) = png.remove_first_chunk(&args.chunk_type) else {
        return Err(anyhow!("no chunk found for {}", args.chunk_type).into());
    };

    fs::write(args.file_path.clone(), png.as_bytes())?;

    Ok(())
}

fn print(args: &PrintArgs) -> Result<()> {
    let bytes = fs::read(&args.file_path)?;
    let png = Png::try_from(bytes.as_ref())?;

    println!("{}", png);

    Ok(())
}
