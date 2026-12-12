//! Mise en forme du HTML officiel pour la lecture intégrale.
//!
//! Le document capturé est un export de traitement de texte : feuille de style
//! embarquée, positionnement absolu, mise en page A4. Il est servi au lecteur
//! dans la page du site, donc nettoyé par liste blanche. Le texte reste
//! verbatim ; seuls tombent la mise en page et tout ce qui pourrait s'exécuter.
//!
//! Ce qui est gardé :
//! - la structure (paragraphes, titres, tableaux, listes, sauts de ligne) ;
//! - l'emphase qui porte du sens (gras, italique, exposant, majuscules,
//!   centrage) ;
//! - les pastilles d'alinéa, images PNG embarquées que l'Assemblée place devant
//!   chaque alinéa numéroté : sans elles, « alinéa 3 » ne se retrouve plus ;
//! - les classes des numéros d'article et du corps de loi, que le site met en
//!   forme lui-même.
//!
//! Le HTML brut en base n'est jamais réécrit : ce nettoyage a lieu à chaque
//! lecture, et l'empreinte publiée reste celle du document capturé.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use ammonia::{Builder, UrlRelative};

static CLEANER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut builder = Builder::empty();
    builder
        .tags(HashSet::from([
            "div", "p", "span", "br", "h1", "h2", "h3", "h4", "h5", "h6", "b", "strong", "i",
            "em", "u", "sup", "sub", "ul", "ol", "li", "table", "thead", "tbody", "tr", "td",
            "th", "img",
        ]))
        .clean_content_tags(HashSet::from(["script", "style", "title", "head"]))
        .generic_attributes(HashSet::from(["style"]))
        .tag_attributes(HashMap::from([
            ("img", HashSet::from(["src", "width", "height", "alt"])),
            ("td", HashSet::from(["colspan", "rowspan"])),
            ("th", HashSet::from(["colspan", "rowspan"])),
        ]))
        .allowed_classes(HashMap::from([(
            "p",
            HashSet::from(["assnat9ArticleNum", "assnatLoiTexte"]),
        )]))
        .filter_style_properties(HashSet::from([
            "font-weight",
            "font-style",
            "text-align",
            "text-transform",
            "text-decoration",
            "vertical-align",
        ]))
        // Seules les images embarquées passent : aucune ressource n'est
        // chargée depuis un autre site à l'ouverture du texte.
        .url_schemes(HashSet::from(["data"]))
        .url_relative(UrlRelative::Deny)
        .strip_comments(true);
    builder
});

pub fn readable_html(document_html: &str) -> String {
    let cleaned = CLEANER.clean(document_html).to_string();
    // Une image embarquée qui ne serait pas une image n'est jamais affichée.
    drop_non_image_data_urls(&cleaned)
}

/// Retire les `src` en `data:` qui ne désignent pas une image PNG, JPEG ou GIF.
fn drop_non_image_data_urls(html: &str) -> String {
    const ALLOWED: [&str; 3] = ["data:image/png;", "data:image/jpeg;", "data:image/gif;"];
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(index) = rest.find("src=\"") {
        let (before, after) = rest.split_at(index + "src=\"".len());
        out.push_str(before);
        let end = after.find('"').unwrap_or(after.len());
        let url = &after[..end];
        if ALLOWED.iter().any(|prefix| url.starts_with(prefix)) {
            out.push_str(url);
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_stylesheet_and_scripts_disappear_with_their_content() {
        let html = readable_html(
            "<html><head><title>T</title><style>body{color:red}</style></head>\
             <body><script>alert(1)</script><p>Texte</p></body></html>",
        );

        assert_eq!(html, "<p>Texte</p>");
    }

    #[test]
    fn meaningful_emphasis_is_kept_and_layout_is_dropped() {
        let html = readable_html(
            "<p style=\"text-align:center; font-size:14pt; position:absolute\">\
             <span style=\"font-weight:bold; letter-spacing:normal\">ASSEMBLÉE</span></p>",
        );

        assert!(html.contains("text-align:center"));
        assert!(html.contains("font-weight:bold"));
        assert!(!html.contains("position"));
        assert!(!html.contains("font-size"));
        assert!(!html.contains("letter-spacing"));
        assert!(html.contains("ASSEMBLÉE"));
    }

    #[test]
    fn article_numbers_keep_their_class_and_other_classes_go() {
        let html = readable_html(
            "<p class=\"assnat9ArticleNum\">Article 1<span style=\"vertical-align:super\">er</span></p>\
             <p class=\"assnatAaucunstyle\">Couverture</p>",
        );

        assert!(html.contains("class=\"assnat9ArticleNum\""));
        assert!(html.contains("vertical-align:super"));
        assert!(!html.contains("assnatAaucunstyle"));
    }

    #[test]
    fn alinea_pastilles_stay_as_embedded_images() {
        let html = readable_html(
            "<p><img src=\"data:image/png;base64,iVBORw0KGgo=\" width=\"45\" height=\"30\" alt=\"\" \
             style=\"margin-left:-65.5pt; position:absolute\" />I. – Texte</p>",
        );

        assert!(html.contains("src=\"data:image/png;base64,iVBORw0KGgo=\""));
        assert!(!html.contains("margin-left"));
        assert!(html.contains("I. – Texte"));
    }

    #[test]
    fn remote_and_non_image_sources_are_never_loaded() {
        let html = readable_html(
            "<img src=\"https://tracker.example/pixel.png\">\
             <img src=\"data:text/html;base64,PHNjcmlwdD4=\">\
             <img src=\"/relative.png\">",
        );

        assert!(!html.contains("tracker.example"));
        assert!(!html.contains("text/html"));
        assert!(!html.contains("relative.png"));
    }

    #[test]
    fn event_handlers_and_links_are_removed() {
        let html = readable_html(
            "<p onclick=\"steal()\"><a href=\"javascript:steal()\">lien</a></p>",
        );

        assert_eq!(html, "<p>lien</p>");
    }
}
