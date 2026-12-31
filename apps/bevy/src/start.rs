//! What the game is started with: the words of the command line or, in a browser, those the page
//! writes in its canvas (`<canvas id="strata" data-opciones="...">`). There is nothing to choose today:
//! what these flags turned on is in every new game, and a page that still writes them works.

/// The start flags a page may write, which do nothing any more. The rest of the command line is for captures, which a
/// browser cannot save.
#[cfg(any(target_arch = "wasm32", test))]
const PAGE_FLAGS: [&str; 2] = ["--decisiones", "--mente"];

#[cfg(not(target_arch = "wasm32"))]
pub fn arguments() -> Vec<String> {
    std::env::args().skip(1).collect()
}

#[cfg(target_arch = "wasm32")]
pub fn arguments() -> Vec<String> {
    let page = web_sys::window().and_then(|window| window.document());
    let canvas = page.and_then(|page| page.get_element_by_id("strata"));
    let asked = canvas.and_then(|canvas| canvas.get_attribute("data-opciones"));
    asked.map_or_else(Vec::new, |asked| page_flags(&asked))
}

#[cfg(any(target_arch = "wasm32", test))]
fn page_flags(asked: &str) -> Vec<String> {
    let mut flags: Vec<String> = Vec::new();
    for word in asked.split_whitespace() {
        if PAGE_FLAGS.contains(&word) && !flags.iter().any(|flag| flag == word) {
            flags.push(word.into());
        }
    }
    flags
}

#[cfg(test)]
mod tests {
    use super::page_flags;

    #[test]
    fn a_page_chooses_only_how_a_game_starts() {
        assert_eq!(page_flags(""), Vec::<String>::new());
        assert_eq!(
            page_flags(" --decisiones  --mente --decisiones"),
            ["--decisiones", "--mente"]
        );
        // A capture stops the game, and a word nobody knows would too.
        assert_eq!(page_flags("--captura a.png --mente"), ["--mente"]);
    }
}
