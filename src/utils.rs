use argh::FromArgs;

pub fn to_human_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * KB;
    const GB: u64 = 1024 * MB;
    const TB: u64 = 1024 * GB;

    if size >= TB {
        format!("{:.2} TB", size as f64 / TB as f64)
    } else if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}

#[derive(FromArgs)]
/// Get size of file or dir
pub struct AppArguments {
    /// show exec time
    #[argh(switch, short = 't')]
    pub time: bool,

    /// show file sizes
    #[argh(switch, short = 's')]
    pub show: bool,

    /// show count of files
    #[argh(switch, short = 'c')]
    pub counter: bool,

    /// path to file or dir, example: sizeof <path>
    #[argh(positional)]
    pub path: String,
}
