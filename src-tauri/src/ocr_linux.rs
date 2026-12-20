//! Linux screen capture (X11) and text recognition with Tesseract, the usual offline OCR engine
//! of Linux distributions (package `tesseract-ocr`, plus `tesseract-ocr-fra` for French). It is
//! run as a program: the image goes in on its standard input, the words and their boxes come
//! back on its output. Nothing leaves the PC.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;

use super::{Image, Line, enlarge};
use crate::win::{self, Rect};

/// Copies this part of the screen (the game, under any overlay).
pub fn capture(area: Rect) -> Result<Image, String> {
    if area.width <= 0 || area.height <= 0 {
        return Err("Nothing to capture.".into());
    }
    let (width, height, pixels) = win::capture(area)?;
    Ok(Image { width, height, pixels })
}

/// The brightest colour channel above which a pixel is text.
const TEXT_LIGHT: u8 = 150;

/**
 * The image as a binary PGM, black text on white, for Tesseract (it reads it from its standard
 * input). The game writes light text on dark and often coloured backgrounds (a stash's tab list
 * on green, orange or red, names on the floor): Tesseract's own binarisation loses most of it
 * in a whole game window, and reads it once each pixel is black (its brightest channel above
 * TEXT_LIGHT: text) or white. Faster too: the background's noise is gone.
 */
fn pgm(image: &Image) -> Vec<u8> {
    let mut out = format!("P5\n{} {}\n255\n", image.width, image.height).into_bytes();
    out.reserve((image.width * image.height) as usize);
    for [b, g, r, _] in image.pixels.as_chunks::<4>().0 {
        out.push(if (*b).max(*g).max(*r) > TEXT_LIGHT { 0 } else { 255 });
    }
    out
}

/**
 * The user's own folder of Tesseract language data ($XDG_DATA_HOME/tessdata, by default
 * ~/.local/share/tessdata), when it has this language: for systems whose Tesseract can't be
 * given more languages (SteamOS ships it with Afrikaans alone, on a read-only system).
 */
fn user_tessdata(language: &str) -> Option<PathBuf> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
    let dir = data.join("tessdata");
    dir.join(format!("{language}.traineddata")).is_file().then_some(dir)
}

/// The error Tesseract gives without the language's data ("Failed loading language 'eng'").
fn missing_language(stderr: &str) -> bool {
    stderr.contains("Failed loading language") || stderr.contains("couldn't load any languages")
}

/// Runs Tesseract on the image and returns its TSV output.
fn tesseract(image: &[u8], language: &str) -> Result<String, String> {
    // The desktop's environment: the system's Tesseract fails with the AppImage's libraries.
    let mut command = crate::external::host_command("tesseract");
    if let Some(dir) = user_tessdata(language) {
        command.arg("--tessdata-dir").arg(dir);
    }
    let mut child = command
        // The TSV output set directly, not by its config file: a --tessdata-dir has none.
        .args(["stdin", "stdout", "-l", language, "--psm", "11", "-c", "tessedit_create_tsv=1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                "Text recognition needs Tesseract: install the tesseract-ocr package (and tesseract-ocr-fra for French).".to_string()
            }
            _ => format!("Text recognition failed: {e}"),
        })?;
    // Written from another thread: a big image fills the pipe before Tesseract answers.
    let mut stdin = child.stdin.take().ok_or("Text recognition failed: no input")?;
    let image = image.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&image));
    let output = child.wait_with_output().map_err(|e| format!("Text recognition failed: {e}"))?;
    let _ = writer.join();
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        if missing_language(&error) {
            return Err(format!(
                "Tesseract has no {language} language data: install it (tesseract-ocr-{language} on Debian/Ubuntu, tesseract-data-{language} on Arch), or put {language}.traineddata in ~/.local/share/tessdata (SteamOS)."
            ));
        }
        return Err(format!("Text recognition failed: {}", error.lines().last().unwrap_or("Tesseract stopped")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Tesseract's language for the game's ("en", "fr").
fn language(game: &str) -> &'static str {
    if game == "fr" { "fra" } else { "eng" }
}

/// Reads the text in the image. `scale`: the image is enlarged this many times first (small
/// game text reads better bigger); the boxes are in the original image's pixels, plus `origin`.
pub fn read(image: &Image, game_language: &str, scale: u32, origin: (i32, i32)) -> Result<Vec<Line>, String> {
    let scale = scale.clamp(1, 4) as i32;
    let big;
    let source = if scale > 1 {
        big = enlarge(image, scale);
        &big
    } else {
        image
    };
    let bytes = pgm(source);
    let tsv = match tesseract(&bytes, language(game_language)) {
        // No French data installed: English still reads most of the modifiers' numbers and names.
        Err(_) if game_language == "fr" => tesseract(&bytes, "eng")?,
        result => result?,
    };
    Ok(lines(&tsv, scale, origin))
}

/// A word Tesseract read, and its box in the image it read.
struct Word {
    text: String,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// The lines of Tesseract's TSV output: its words grouped by block, paragraph and line.
fn lines(tsv: &str, scale: i32, origin: (i32, i32)) -> Vec<Line> {
    // (block, paragraph, line) -> its words.
    let mut grouped: BTreeMap<(u32, u32, u32), Vec<Word>> = BTreeMap::new();
    for row in tsv.lines().skip(1) {
        let f: Vec<&str> = row.split('\t').collect();
        // level, page, block, paragraph, line, word, left, top, width, height, confidence, text
        if f.len() < 12 || f[0] != "5" {
            continue;
        }
        let text = f[11].trim();
        if text.is_empty() {
            continue;
        }
        let n = |i: usize| f[i].parse::<i32>().unwrap_or(0);
        let key = (n(2) as u32, n(3) as u32, n(4) as u32);
        let (left, top) = (n(6), n(7));
        grouped.entry(key).or_default().push(Word { text: text.to_string(), left, top, right: left + n(8), bottom: top + n(9) });
    }
    let mut lines: Vec<Line> = grouped
        .into_values()
        .map(|words| {
            let x0 = words.iter().map(|w| w.left).min().unwrap_or(0);
            let y0 = words.iter().map(|w| w.top).min().unwrap_or(0);
            let x1 = words.iter().map(|w| w.right).max().unwrap_or(0);
            let y1 = words.iter().map(|w| w.bottom).max().unwrap_or(0);
            Line {
                text: words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" "),
                x: origin.0 + x0 / scale,
                y: origin.1 + y0 / scale,
                width: (x1 - x0) / scale,
                height: (y1 - y0) / scale,
            }
        })
        .collect();
    lines.sort_by_key(|l| (l.y, l.x));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_missing_language_data_from_other_failures() {
        // SteamOS's Tesseract, which has Afrikaans data only.
        let steamos = "Error opening data file /usr/share/tessdata/eng.traineddata\nPlease make sure the TESSDATA_PREFIX environment variable is set to your \"tessdata\" directory.\nFailed loading language 'eng'\nTesseract couldn't load any languages!\nCould not initialize tesseract.\n";
        assert!(missing_language(steamos));
        assert!(!missing_language("Error in pixReadStream: Unknown format: no pix returned\n"));
    }

    #[test]
    fn groups_words_into_lines() {
        let tsv = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
                   1\t1\t0\t0\t0\t0\t0\t0\t400\t200\t-1\t\n\
                   5\t1\t1\t1\t1\t1\t20\t40\t60\t20\t95\tRune\n\
                   5\t1\t1\t1\t1\t2\t90\t42\t40\t20\t95\tof\n\
                   5\t1\t1\t1\t1\t3\t140\t40\t80\t22\t95\tSummer\n\
                   5\t1\t2\t1\t1\t1\t20\t100\t60\t20\t95\tVision\n";
        let lines = lines(tsv, 2, (1000, 500));
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "Rune of Summer");
        assert_eq!((lines[0].x, lines[0].y, lines[0].width, lines[0].height), (1010, 520, 100, 11));
        assert_eq!(lines[1].text, "Vision");
    }

    #[test]
    fn light_text_becomes_black_on_white() {
        // BGRA: light grey text, beige text on a green tab, a dark background, a mid green.
        let pixels = [[200, 200, 200, 255], [120, 190, 210, 255], [20, 25, 30, 255], [40, 120, 30, 255]].concat();
        let image = Image { width: 4, height: 1, pixels };
        assert_eq!(pgm(&image), b"P5\n4 1\n255\n\x00\x00\xff\xff".to_vec());
    }
}
