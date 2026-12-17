use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

const ICON_ARROWRIGHT: &[u8] = include_bytes!("../assets/icons/ArrowRight.svg");
const ICON_ARROWUPFROMLINE: &[u8] = include_bytes!("../assets/icons/ArrowUpFromLine.svg");
const ICON_BARCHART3: &[u8] = include_bytes!("../assets/icons/BarChart3.svg");
const ICON_BOOKOPEN: &[u8] = include_bytes!("../assets/icons/BookOpen.svg");
const ICON_BRACES: &[u8] = include_bytes!("../assets/icons/Braces.svg");
const ICON_CHECK: &[u8] = include_bytes!("../assets/icons/Check.svg");
const ICON_CHEVRONDOWN: &[u8] = include_bytes!("../assets/icons/ChevronDown.svg");
const ICON_CHEVRONLEFT: &[u8] = include_bytes!("../assets/icons/ChevronLeft.svg");
const ICON_CHEVRONRIGHT: &[u8] = include_bytes!("../assets/icons/ChevronRight.svg");
const ICON_CLOCK: &[u8] = include_bytes!("../assets/icons/Clock.svg");
const ICON_CODE: &[u8] = include_bytes!("../assets/icons/Code.svg");
const ICON_COPY: &[u8] = include_bytes!("../assets/icons/Copy.svg");
const ICON_DOWNLOAD: &[u8] = include_bytes!("../assets/icons/Download.svg");
const ICON_EDIT2: &[u8] = include_bytes!("../assets/icons/Edit2.svg");
const ICON_EYE: &[u8] = include_bytes!("../assets/icons/Eye.svg");
const ICON_GITBRANCH: &[u8] = include_bytes!("../assets/icons/GitBranch.svg");
const ICON_HASH: &[u8] = include_bytes!("../assets/icons/Hash.svg");
const ICON_IMAGE: &[u8] = include_bytes!("../assets/icons/Image.svg");
const ICON_INFO: &[u8] = include_bytes!("../assets/icons/Info.svg");
const ICON_KEYBOARD: &[u8] = include_bytes!("../assets/icons/Keyboard.svg");
const ICON_LAYERS: &[u8] = include_bytes!("../assets/icons/Layers.svg");
const ICON_LOADER: &[u8] = include_bytes!("../assets/icons/Loader.svg");
const ICON_MINUS: &[u8] = include_bytes!("../assets/icons/Minus.svg");
const ICON_PACKAGE: &[u8] = include_bytes!("../assets/icons/Package.svg");
const ICON_PALETTE: &[u8] = include_bytes!("../assets/icons/Palette.svg");
const ICON_PLAY: &[u8] = include_bytes!("../assets/icons/Play.svg");
const ICON_PLUS: &[u8] = include_bytes!("../assets/icons/Plus.svg");
const ICON_REFRESHCW: &[u8] = include_bytes!("../assets/icons/RefreshCw.svg");
const ICON_SEARCH: &[u8] = include_bytes!("../assets/icons/Search.svg");
const ICON_SETTINGS: &[u8] = include_bytes!("../assets/icons/Settings.svg");
const ICON_TERMINAL: &[u8] = include_bytes!("../assets/icons/Terminal.svg");
const ICON_TRASH: &[u8] = include_bytes!("../assets/icons/Trash.svg");
const ICON_TARGET: &[u8] = include_bytes!("../assets/icons/Target.svg");
const ICON_TYPE: &[u8] = include_bytes!("../assets/icons/Type.svg");
const ICON_UPLOAD: &[u8] = include_bytes!("../assets/icons/Upload.svg");
const ICON_VARIABLE: &[u8] = include_bytes!("../assets/icons/Variable.svg");
const ICON_WAND2: &[u8] = include_bytes!("../assets/icons/Wand2.svg");
const ICON_WORKFLOW: &[u8] = include_bytes!("../assets/icons/Workflow.svg");
const ICON_X: &[u8] = include_bytes!("../assets/icons/X.svg");
const ICON_ZAP: &[u8] = include_bytes!("../assets/icons/Zap.svg");

const LOGO_SVG: &str = include_str!("../assets/logo.svg");

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(match path {
            "logo.svg" => Some(Cow::Borrowed(LOGO_SVG.as_bytes())),
            "icons/ArrowRight.svg" => Some(Cow::Borrowed(ICON_ARROWRIGHT)),
            "icons/ArrowUpFromLine.svg" => Some(Cow::Borrowed(ICON_ARROWUPFROMLINE)),
            "icons/BarChart3.svg" => Some(Cow::Borrowed(ICON_BARCHART3)),
            "icons/BookOpen.svg" => Some(Cow::Borrowed(ICON_BOOKOPEN)),
            "icons/Braces.svg" => Some(Cow::Borrowed(ICON_BRACES)),
            "icons/Check.svg" => Some(Cow::Borrowed(ICON_CHECK)),
            "icons/ChevronDown.svg" => Some(Cow::Borrowed(ICON_CHEVRONDOWN)),
            "icons/ChevronLeft.svg" => Some(Cow::Borrowed(ICON_CHEVRONLEFT)),
            "icons/ChevronRight.svg" => Some(Cow::Borrowed(ICON_CHEVRONRIGHT)),
            "icons/Clock.svg" => Some(Cow::Borrowed(ICON_CLOCK)),
            "icons/Code.svg" => Some(Cow::Borrowed(ICON_CODE)),
            "icons/Copy.svg" => Some(Cow::Borrowed(ICON_COPY)),
            "icons/Download.svg" => Some(Cow::Borrowed(ICON_DOWNLOAD)),
            "icons/Edit2.svg" => Some(Cow::Borrowed(ICON_EDIT2)),
            "icons/Eye.svg" => Some(Cow::Borrowed(ICON_EYE)),
            "icons/GitBranch.svg" => Some(Cow::Borrowed(ICON_GITBRANCH)),
            "icons/Hash.svg" => Some(Cow::Borrowed(ICON_HASH)),
            "icons/Image.svg" => Some(Cow::Borrowed(ICON_IMAGE)),
            "icons/Info.svg" => Some(Cow::Borrowed(ICON_INFO)),
            "icons/Keyboard.svg" => Some(Cow::Borrowed(ICON_KEYBOARD)),
            "icons/Layers.svg" => Some(Cow::Borrowed(ICON_LAYERS)),
            "icons/Loader.svg" => Some(Cow::Borrowed(ICON_LOADER)),
            "icons/Minus.svg" => Some(Cow::Borrowed(ICON_MINUS)),
            "icons/Package.svg" => Some(Cow::Borrowed(ICON_PACKAGE)),
            "icons/Palette.svg" => Some(Cow::Borrowed(ICON_PALETTE)),
            "icons/Play.svg" => Some(Cow::Borrowed(ICON_PLAY)),
            "icons/Plus.svg" => Some(Cow::Borrowed(ICON_PLUS)),
            "icons/RefreshCw.svg" => Some(Cow::Borrowed(ICON_REFRESHCW)),
            "icons/Search.svg" => Some(Cow::Borrowed(ICON_SEARCH)),
            "icons/Settings.svg" => Some(Cow::Borrowed(ICON_SETTINGS)),
            "icons/Terminal.svg" => Some(Cow::Borrowed(ICON_TERMINAL)),
            "icons/Target.svg" => Some(Cow::Borrowed(ICON_TARGET)),
            "icons/Trash.svg" => Some(Cow::Borrowed(ICON_TRASH)),
            "icons/Type.svg" => Some(Cow::Borrowed(ICON_TYPE)),
            "icons/Upload.svg" => Some(Cow::Borrowed(ICON_UPLOAD)),
            "icons/Variable.svg" => Some(Cow::Borrowed(ICON_VARIABLE)),
            "icons/Wand2.svg" => Some(Cow::Borrowed(ICON_WAND2)),
            "icons/Workflow.svg" => Some(Cow::Borrowed(ICON_WORKFLOW)),
            "icons/X.svg" => Some(Cow::Borrowed(ICON_X)),
            "icons/Zap.svg" => Some(Cow::Borrowed(ICON_ZAP)),
            _ => None,
        })
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec!["icons/ArrowRight.svg", "icons/ArrowUpFromLine.svg", "icons/BarChart3.svg", "icons/BookOpen.svg", "icons/Braces.svg", "icons/Check.svg", "icons/ChevronDown.svg", "icons/ChevronLeft.svg", "icons/ChevronRight.svg", "icons/Clock.svg", "icons/Code.svg", "icons/Copy.svg", "icons/Download.svg", "icons/Edit2.svg", "icons/Eye.svg", "icons/GitBranch.svg", "icons/Hash.svg", "icons/Image.svg", "icons/Info.svg", "icons/Keyboard.svg", "icons/Layers.svg", "icons/Loader.svg", "icons/Minus.svg", "icons/Package.svg", "icons/Palette.svg", "icons/Play.svg", "icons/Plus.svg", "icons/RefreshCw.svg", "icons/Search.svg", "icons/Settings.svg", "icons/Terminal.svg", "icons/Target.svg", "icons/Trash.svg", "icons/Type.svg", "icons/Upload.svg", "icons/Variable.svg", "icons/Wand2.svg", "icons/Workflow.svg", "icons/X.svg", "icons/Zap.svg", "logo.svg"]
            .into_iter()
            .map(SharedString::from)
            .collect())
    }
}
