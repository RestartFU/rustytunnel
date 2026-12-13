pub const BLACK: &str = "§0";
pub const DARK_BLUE: &str = "§1";
pub const DARK_GREEN: &str = "§2";
pub const DARK_AQUA: &str = "§3";
pub const DARK_RED: &str = "§4";
pub const DARK_PURPLE: &str = "§5";
pub const ORANGE: &str = "§6";
pub const GREY: &str = "§7";
pub const DARK_GREY: &str = "§8";
pub const BLUE: &str = "§9";
pub const GREEN: &str = "§a";
pub const AQUA: &str = "§b";
pub const RED: &str = "§c";
pub const PURPLE: &str = "§d";
pub const YELLOW: &str = "§e";
pub const WHITE: &str = "§f";
pub const DARK_YELLOW: &str = "§g";
pub const QUARTZ: &str = "§h";
pub const IRON: &str = "§i";
pub const NETHERITE: &str = "§j";
pub const OBFUSCATED: &str = "§k";
pub const BOLD: &str = "§l";
pub const REDSTONE: &str = "§m";
pub const COPPER: &str = "§n";
pub const ITALIC: &str = "§o";
pub const GOLD: &str = "§p";
pub const EMERALD: &str = "§q";
pub const RESET: &str = "§r";
pub const DIAMOND: &str = "§s";
pub const LAPIS: &str = "§t";
pub const AMETHYST: &str = "§u";
pub const RESIN: &str = "§v";
fn format(name: &str) -> Option<&'static str> {
    Some(match name {
        "black" => BLACK,
        "dark-blue" => DARK_BLUE,
        "dark-green" => DARK_GREEN,
        "dark-aqua" => DARK_AQUA,
        "dark-red" => DARK_RED,
        "dark-purple" => DARK_PURPLE,
        "orange" => ORANGE,
        "grey" => GREY,
        "dark-grey" => DARK_GREY,
        "blue" => BLUE,
        "green" => GREEN,
        "aqua" => AQUA,
        "red" => RED,
        "purple" => PURPLE,
        "yellow" => YELLOW,
        "white" => WHITE,
        "dark-yellow" => DARK_YELLOW,
        "quartz" => QUARTZ,
        "iron" => IRON,
        "netherite" => NETHERITE,
        "obfuscated" => OBFUSCATED,
        "bold" => BOLD,
        "b" => BOLD,
        "redstone" => REDSTONE,
        "copper" => COPPER,
        "gold" => GOLD,
        "emerald" => EMERALD,
        "italic" => ITALIC,
        "i" => ITALIC,
        "diamond" => DIAMOND,
        "lapis" => LAPIS,
        "amethyst" => AMETHYST,
        "resin" => RESIN,
        _ => return None,
    })
}
fn escape(code: &str) -> Option<&'static str> {
    Some(match code {
        BLACK => "\x1b[38;5;16m",
        DARK_BLUE => "\x1b[38;5;19m",
        DARK_GREEN => "\x1b[38;5;34m",
        DARK_AQUA => "\x1b[38;5;37m",
        DARK_RED => "\x1b[38;5;124m",
        DARK_PURPLE => "\x1b[38;5;127m",
        ORANGE => "\x1b[38;5;214m",
        GREY => "\x1b[38;5;145m",
        DARK_GREY => "\x1b[38;5;59m",
        BLUE => "\x1b[38;5;63m",
        GREEN => "\x1b[38;5;83m",
        AQUA => "\x1b[38;5;87m",
        RED => "\x1b[38;5;203m",
        PURPLE => "\x1b[38;5;207m",
        YELLOW => "\x1b[38;5;227m",
        WHITE => "\x1b[38;5;231m",
        DARK_YELLOW => "\x1b[38;5;226m",
        QUARTZ => "\x1b[38;5;224m",
        IRON => "\x1b[38;5;251m",
        NETHERITE => "\x1b[38;5;234m",
        REDSTONE => "\x1b[38;5;1m",
        COPPER => "\x1b[38;5;216m",
        GOLD => "\x1b[38;5;220m",
        EMERALD => "\x1b[38;5;71m",
        DIAMOND => "\x1b[38;5;122m",
        LAPIS => "\x1b[38;5;4m",
        AMETHYST => "\x1b[38;5;171m",
        RESIN => "\x1b[38;5;172m",
        OBFUSCATED => "",
        BOLD => "\x1b[1m",
        ITALIC => "\x1b[3m",
        RESET => "\x1b[m",
        _ => return None,
    })
}
fn replace(text: &str, ansi: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == '§'
            && let Some(&(j, k)) = chars.peek()
            && let Some(code) = escape(&text[i..j + k.len_utf8()])
        {
            chars.next();
            if ansi {
                out.push_str(code);
            }
            continue;
        }
        out.push(c);
    }
    out
}
pub fn clean(text: &str) -> String {
    replace(text, false)
}
pub fn ansi(text: &str) -> String {
    replace(text, true)
}
pub fn colour(mut text: &str) -> String {
    let mut out = String::new();
    let mut stack = Vec::new();
    if !text.is_empty() {
        out.push_str(RESET);
    }
    while !text.is_empty() {
        let split = if text.starts_with('<') {
            text.find('>').map_or(text.len(), |i| i + 1)
        } else {
            text.find('<').unwrap_or(text.len())
        };
        let (fragment, rest) = text.split_at(split);
        text = rest;
        if let Some(tag) = fragment.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {
            let name = tag
                .trim_start_matches('/')
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if let Some(code) = format(&name) {
                if !tag.starts_with('/') {
                    stack.push(code);
                    continue;
                }
                if let Some(pos) = stack.iter().position(|&x| x == code) {
                    stack.remove(pos);
                    continue;
                }
            }
        }
        for code in &stack {
            out.push_str(code);
        }
        out.push_str(&html_escape::decode_html_entities(fragment));
        if !stack.is_empty() {
            out.push_str(RESET);
        }
    }
    out
}
