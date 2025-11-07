use bevy::{
    asset::{io::Reader, AssetLoader, LoadContext},
    prelude::*,
    reflect::TypePath,
};
use serde::Deserialize;
use thiserror::Error;

#[derive(Asset, TypePath, Debug, Deserialize)]
pub struct TextAsset {
    pub contents: String,
}

#[derive(Default, Debug)]
struct TextAssetLoader;

/// Possible errors that can be produced by [`TextAssetLoader`]
#[non_exhaustive]
#[derive(Debug, Error)]
enum TextAssetLoaderError {
    /// An [IO](std::io) Error
    #[error("Could not load asset: {0}")]
    Io(#[from] std::io::Error),
}

impl AssetLoader for TextAssetLoader {
    type Asset = TextAsset;
    type Settings = ();
    type Error = TextAssetLoaderError;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        //turn from bytes to string
        let custom_asset = TextAsset {
            contents: String::from_utf8_lossy(&bytes).into(),
        };
        Ok(custom_asset)
    }

    fn extensions(&self) -> &[&str] {
        &["txt"]
    }
}

pub fn text_asset_plugin(app: &mut App) {
    app.init_asset::<TextAsset>()
        .init_asset_loader::<TextAssetLoader>();
}
