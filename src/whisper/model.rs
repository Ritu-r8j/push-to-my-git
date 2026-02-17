use anyhow::{Context, Result};
use directories::ProjectDirs;
use mutter::{Model, ModelType};
use std::path::PathBuf;

pub struct WhisperModel {
    model: Model,
    model_path: PathBuf,
}

impl WhisperModel {
    pub async fn new(model_name: &str) -> Result<Self> {
        let model_type = Self::parse_model_type(model_name)?;

        println!("Downloading Whisper model: {} (this may take a while)...", model_name);
        let model = Model::download(&model_type)
            .map_err(|e| anyhow::anyhow!("Failed to download Whisper model: {:?}", e))?;

        let model_path = Self::get_model_cache_path(&model_type)?;

        println!("Model loaded successfully!");

        Ok(Self { model, model_path })
    }
    
    pub fn inner(&self) -> &Model {
        &self.model
    }
    
    pub fn model_path(&self) -> &PathBuf {
        &self.model_path
    }
    
    fn parse_model_type(name: &str) -> Result<ModelType> {
        match name.to_lowercase().as_str() {
            "tiny" => Ok(ModelType::Tiny),
            "tiny.en" => Ok(ModelType::TinyEn),
            "base" => Ok(ModelType::Base),
            "base.en" => Ok(ModelType::BaseEn),
            "small" => Ok(ModelType::Small),
            "small.en" => Ok(ModelType::SmallEn),
            "medium" => Ok(ModelType::Medium),
            "medium.en" => Ok(ModelType::MediumEn),
            "large-v1" => Ok(ModelType::LargeV1),
            "large-v2" => Ok(ModelType::LargeV2),
            "large-v3" => Ok(ModelType::LargeV3),
            _ => anyhow::bail!("Unknown model type: {}", name),
        }
    }
    
    fn get_model_cache_path(model_type: &ModelType) -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("com", "whisperflow", "whisperflow")
            .context("Failed to get project directories")?;

        let cache_dir = proj_dirs.cache_dir();
        std::fs::create_dir_all(cache_dir)
            .context("Failed to create cache directory")?;

        let model_name = match model_type {
            ModelType::Tiny => "tiny",
            ModelType::TinyEn => "tiny.en",
            ModelType::Base => "base",
            ModelType::BaseEn => "base.en",
            ModelType::Small => "small",
            ModelType::SmallEn => "small.en",
            ModelType::Medium => "medium",
            ModelType::MediumEn => "medium.en",
            ModelType::LargeV1 => "large-v1",
            ModelType::LargeV2 => "large-v2",
            ModelType::LargeV3 => "large-v3",
        };
        let model_filename = format!("ggml-{}.bin", model_name);
        Ok(cache_dir.join(model_filename))
    }
}
