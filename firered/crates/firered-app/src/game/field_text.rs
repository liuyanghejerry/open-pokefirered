use super::*;

/// `sTextSpeedFrameDelays`（src/new_menu_helpers.c:27-32, M267）—— OPTION 的
/// TEXT SPEED 每一档"每字几帧"：SLOW 8 / MID 4 / FAST 1。两个文本入口都用它：
/// 对话盒的打印机（`Dialogue::tick`）与对战消息框的打印机
/// （`Battle::per_char`，M898）。原作那条路是 `GetTextSpeedSetting()`
/// （src/new_menu_helpers.c:658-664：取值大于 `OPTIONS_TEXT_SPEED_FAST` 就改写回
/// MID，再返回 `sTextSpeedFrameDelays[...]` —— 返回的就是"每字几帧"），端口的
/// `Game::text_speed` 是同一个读数的档位。
pub(crate) fn text_speed_per_char(text_speed: u8) -> u32 {
    match text_speed {
        0 => 8,
        1 => 4,
        _ => 1,
    }
}

/// 换行那一拍要几帧 —— `CHAR_NEWLINE` 的那条链：`RenderText` 在计数器归零那一
/// 格读到 `\n`，先把它重新装到 `textSpeed`（= `per - 1`，src/text.c:656）再返回
/// `RENDER_REPEAT`（src/text.c:663-666），而 `RenderFont` 的 `while (TRUE)` 只要
/// 拿到 2 就立刻原地再转一圈（src/text_printer.c:145-153）—— 那一圈把刚装上的
/// 计数器用掉一格。所以换行后的第一个字比字距多等 `per - 1` 帧：MID 3 帧、
/// SLOW 7 帧、FAST 0 帧（`textSpeed` 为 0 时 `delayCounter && textSpeed` 那条
/// 短路让换行在同一帧里就被跨过去）。三个用尺的地方都在这里取数：
/// `glyphs_revealed` / `glyphs_total_frames`（对战消息框，M898）与场地框的
/// 打印机（`Dialogue::tick`，M899）。
pub(crate) fn line_break_frames(per: u32) -> u32 {
    per.max(1) - 1
}

/// 真机 `RenderText` 的计数器节拍（src/text.c:638-656）走 `frames` 帧之后，
/// 这条多行消息已经有几个字上屏。规则两条：
///
/// * 字与字之间 `per` 帧：`AddTextPrinter` 把 `delayCounter` 置 0、把
///   `textSpeed` 置成 `per - 1`（src/text_printer.c:68-78），所以第一跑直接出
///   第一个字，之后第 k 个字落在 `k * per` 帧上（`delayCounter` 一直在
///   `per - 1` 与 0 之间循环）；
/// * **换行那一拍多花 `per - 1` 帧**：`CHAR_NEWLINE` 在 `delayCounter` 归零那
///   一格被读到，`RenderText` 把它重新装到 `textSpeed`（= `per - 1`）之后返回
///   `RENDER_REPEAT`，`RenderFont` 立刻转一圈回来 —— 那一圈就把计数器的第一格
///   用掉了，所以换行后的第一个字比字距晚 `per - 1` 帧（MID 3 帧、SLOW 7 帧、
///   FAST 0 帧）。M898 用对战消息框的开场问候逐帧量到：真机第一行最后一个字在
///   21297、第二行第一个字在 21304（差 7 = `2 * per - 1`），端口原来是 4。
///
/// 行与行之间的边界就是原作字符串里的 `\n`：端口的 `Vec<String>` 一个元素
/// 一行，但**末尾的空行是占位**（`vec![line, String::new()]` 那几处的消息在原作
/// 里只有一行、没有 `\n`），所以空的下一行不收费。
pub(crate) fn glyphs_revealed(lines: &[String], frames: u32, per: u32) -> usize {
    let per = per.max(1);
    let mut left = frames as i64;
    let mut shown = 0usize;
    for (i, line) in lines.iter().enumerate() {
        if i > 0 && !line.is_empty() {
            left -= line_break_frames(per) as i64;
        }
        for _ in line.chars() {
            if left < per as i64 {
                return shown;
            }
            left -= per as i64;
            shown += 1;
        }
    }
    shown
}

/// 整条消息打完（最后一个字上屏）需要多少帧 —— `glyphs_revealed` 的同一把尺。
pub(crate) fn glyphs_total_frames(lines: &[String], per: u32) -> u32 {
    let per = per.max(1);
    let mut frames = 0u32;
    for (i, line) in lines.iter().enumerate() {
        if i > 0 && !line.is_empty() {
            frames += line_break_frames(per);
        }
        frames += per * line.chars().count() as u32;
    }
    frames
}

/// One line of Latin-font text at (x, y) — the glyph loop the dialogue box
/// shares with its YES/NO prompt.
pub(super) fn draw_latin_text(fb: &mut FrameBuffer, text: &str, x: i32, y: i32) {
    let mut pen_x = x;
    for ch in text.chars() {
        let Some(code) = LatinFont::code_char(ch) else {
            pen_x += 8;
            continue;
        };
        for gy in 0..firered_data::font::GLYPH_H {
            for gx in 0..firered_data::font::GLYPH_W {
                let shade = LatinFont::shade(code, gx, gy);
                // 1 = dark body, 2 = light drop shadow; 0 and 3 are
                // background (see draw_dialogue).
                if shade != 1 && shade != 2 {
                    continue;
                }
                let g = firered_data::font::INK_SHADES[shade as usize];
                let (px, py) = (pen_x + gx as i32, y + gy as i32);
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(px as u32, py as u32, Rgba::rgb(g, g, g));
                }
            }
        }
        pen_x += LatinFont::width(code) as i32 + 1;
    }
}
