use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ImageRenderStatus {
    Rendered,
    Unsupported,
    MissingFile,
    DecodeFailed(String),
    RenderFailed(String),
}

pub fn image_logo_feature_enabled() -> bool {
    cfg!(feature = "image-logo")
}

pub fn can_attempt_image_render(path: Option<&Path>) -> ImageRenderStatus {
    let Some(path) = path else {
        return ImageRenderStatus::MissingFile;
    };

    if !path.exists() {
        return ImageRenderStatus::MissingFile;
    }

    ImageRenderStatus::Unsupported
}
