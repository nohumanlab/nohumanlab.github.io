// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Sovereign SEO structured-data & discovery emitter: unified Schema.org `@graph` JSON-LD,
//! `robots.txt`, bilingual `sitemap.xml` (`xhtml:link`), and bilingual RFC 4287 `feed.xml`.

use crate::markdown::html_escape;
use crate::pages_shell::PageMeta;
use crate::posts_catalog::{
    find_post_by_path, post_citation_title, POSTS, POSTS_INDEX_EN_PATH, POSTS_INDEX_TH_PATH,
    POSTS_INDEX_ZH_PATH,
};
use crate::ssot::{
    SiteLang, BRAND_LOGO_MARK_512, CANONICAL_ORIGIN, CONTACT_EMAIL, ENTITY_ALTERNATE_NAMES,
    ENTITY_DISAMBIGUATION_EN, ENTITY_DISAMBIGUATION_TH, ENTITY_DISAMBIGUATION_ZH,
    ENTITY_KNOWS_ABOUT, LAB_CITY_EN, LAB_COUNTRY_CODE, OFFICIAL_SAME_AS_URLS, SECURITY_EMAIL,
    SITE_LASTMOD_DATE, SITE_NAME, SITE_ROUTES,
};

/// Escapes untrusted or structured text for safe embedding inside `<script type="application/ld+json">`.
/// Neutralizes `<`, `>`, and `&` so `</script>` breakout is impossible.
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            _ => out.push(ch),
        }
    }
    out
}

fn json_string_array(items: &[&str]) -> String {
    let mut out = String::with_capacity(items.len() * 24 + 2);
    out.push('[');
    for (idx, item) in items.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&json_escape(item));
        out.push('"');
    }
    out.push(']');
    out
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub(crate) fn format_same_as_json(urls: &[Option<&str>]) -> String {
    urls.iter()
        .copied()
        .flatten()
        .map(|u| format!("\"{}\"", json_escape(u)))
        .collect::<Vec<_>>()
        .join(",")
}

/// Emits Google Scholar (Highwire Press) citation `<meta>` tags strictly on Research Dossier pages
/// (`POSTS` EN + TH). Returns an empty string on non-dossier pages (Home, Archive, Chronicle, Security, 404).
pub fn build_scholar_meta_tags(meta: &PageMeta<'_>, canonical_url: &str) -> String {
    if meta.is_error_page {
        return String::new();
    }
    let Some(post) = find_post_by_path(meta.canonical_path) else {
        return String::new();
    };
    let title_esc = html_escape(post_citation_title(post, meta.lang));
    let author_esc = html_escape(SITE_NAME);
    let pub_date_scholar = html_escape(&post.published_date.replace('-', "/"));
    let report_esc = html_escape(post.report_number);
    let lang_esc = html_escape(SiteLang::from_tag(meta.lang).scholar_lang());
    let url_esc = html_escape(canonical_url);
    format!(
        "\n  <meta name=\"citation_title\" content=\"{title_esc}\"/>\
         \n  <meta name=\"citation_author\" content=\"{author_esc}\"/>\
         \n  <meta name=\"citation_publication_date\" content=\"{pub_date_scholar}\"/>\
         \n  <meta name=\"citation_technical_report_number\" content=\"{report_esc}\"/>\
         \n  <meta name=\"citation_technical_report_institution\" content=\"{author_esc}\"/>\
         \n  <meta name=\"citation_language\" content=\"{lang_esc}\"/>\
         \n  <meta name=\"citation_public_url\" content=\"{url_esc}\"/>"
    )
}

/// Emits a unified Schema.org `@graph` JSON-LD block containing:
/// - `ResearchOrganization` (with positive `disambiguatingDescription`, `alternateName`, `knowsAbout`, `contactPoint`, `sameAs`)
/// - `WebSite`
/// - `WebPage` or `TechArticle` (`mainEntityOfPage`, `isPartOf`, `@id`-linked `author`/`publisher`)
/// - `BreadcrumbList` on all non-root pages
pub fn build_json_ld_graph(meta: &PageMeta<'_>, canonical_url: &str) -> String {
    if meta.is_error_page {
        return String::new();
    }

    let title_j = json_escape(meta.title);
    let desc_j = json_escape(meta.description);
    let lang_j = json_escape(meta.lang);
    let url_j = json_escape(canonical_url);
    let site_j = json_escape(SITE_NAME);
    let origin_j = json_escape(CANONICAL_ORIGIN);
    let og_img_j = json_escape(&format!("{CANONICAL_ORIGIN}/assets/og-card.png"));
    let logo_url_j = json_escape(&format!("{CANONICAL_ORIGIN}{BRAND_LOGO_MARK_512}"));
    let contact_j = json_escape(CONTACT_EMAIL);
    let sec_email_j = json_escape(SECURITY_EMAIL);
    let city_j = json_escape(LAB_CITY_EN);
    let country_j = json_escape(LAB_COUNTRY_CODE);

    let site_lang = SiteLang::from_tag(meta.lang);
    let disambig_j = json_escape(match site_lang {
        SiteLang::Th => ENTITY_DISAMBIGUATION_TH,
        SiteLang::Zh => ENTITY_DISAMBIGUATION_ZH,
        SiteLang::En => ENTITY_DISAMBIGUATION_EN,
    });
    let alt_names_j = json_string_array(&ENTITY_ALTERNATE_NAMES);
    let knows_about_j = json_string_array(&ENTITY_KNOWS_ABOUT);

    let same_as = format_same_as_json(&OFFICIAL_SAME_AS_URLS);

    let org_node = format!(
        "{{\
         \"@type\":\"ResearchOrganization\",\
         \"@id\":\"{origin_j}/#organization\",\
         \"name\":\"{site_j}\",\
         \"alternateName\":{alt_names_j},\
         \"url\":\"{origin_j}/\",\
         \"logo\":{{\"@type\":\"ImageObject\",\"url\":\"{logo_url_j}\",\"width\":512,\"height\":512}},\
         \"description\":\"{disambig_j}\",\
         \"disambiguatingDescription\":\"{disambig_j}\",\
         \"location\":{{\"@type\":\"Place\",\"address\":{{\"@type\":\"PostalAddress\",\"addressLocality\":\"{city_j}\",\"addressCountry\":\"{country_j}\"}}}},\
         \"knowsAbout\":{knows_about_j},\
         \"email\":\"mailto:{contact_j}\",\
         \"contactPoint\":[\
           {{\"@type\":\"ContactPoint\",\"contactType\":\"research inquiries\",\"email\":\"{contact_j}\",\"availableLanguage\":[\"en\",\"th\",\"zh-Hans\"]}},\
           {{\"@type\":\"ContactPoint\",\"contactType\":\"security\",\"email\":\"{sec_email_j}\",\"url\":\"{origin_j}/.well-known/security.txt\",\"availableLanguage\":[\"en\",\"th\",\"zh-Hans\"]}}\
         ],\
         \"sameAs\":[{same_as}]\
         }}"
    );

    let website_node = format!(
        "{{\
         \"@type\":\"WebSite\",\
         \"@id\":\"{origin_j}/#website\",\
         \"url\":\"{origin_j}/\",\
         \"name\":\"{site_j}\",\
         \"alternateName\":\"nohumanlab.com\",\
         \"inLanguage\":[\"en\",\"th\",\"zh-Hans\"],\
         \"publisher\":{{\"@id\":\"{origin_j}/#organization\"}}\
         }}"
    );

    let is_root = meta.canonical_path == "/"
        || meta.canonical_path == "/th/"
        || meta.canonical_path == "/zh/";
    let is_collection = meta.canonical_path == POSTS_INDEX_EN_PATH
        || meta.canonical_path == POSTS_INDEX_TH_PATH
        || meta.canonical_path == POSTS_INDEX_ZH_PATH;
    let is_post_detail = meta.canonical_path.starts_with("/posts/") && !is_collection;
    let breadcrumb_ref = if is_root {
        String::new()
    } else {
        format!(",\"breadcrumb\":{{\"@id\":\"{url_j}#breadcrumb\"}}")
    };

    let page_node = if let Some(pub_date) = meta.published_date {
        let date_j = json_escape(pub_date);
        let keywords_j = json_escape(&ENTITY_KNOWS_ABOUT.join(", "));
        let identifier_field = if let Some(post) = find_post_by_path(meta.canonical_path) {
            format!(",\"identifier\":\"{}\"", json_escape(post.report_number))
        } else {
            String::new()
        };
        format!(
            "{{\
             \"@type\":\"TechArticle\",\
             \"@id\":\"{url_j}#article\",\
             \"headline\":\"{title_j}\",\
             \"description\":\"{desc_j}\",\
             \"inLanguage\":\"{lang_j}\",\
             \"datePublished\":\"{date_j}\",\
             \"dateModified\":\"{SITE_LASTMOD_DATE}\",\
             \"url\":\"{url_j}\",\
             \"mainEntityOfPage\":{{\"@type\":\"WebPage\",\"@id\":\"{url_j}\"}},\
             \"isPartOf\":{{\"@id\":\"{origin_j}/#website\"}},\
             \"image\":{{\"@type\":\"ImageObject\",\"url\":\"{og_img_j}\",\"width\":1200,\"height\":630}},\
             \"author\":{{\"@id\":\"{origin_j}/#organization\"}},\
             \"publisher\":{{\"@id\":\"{origin_j}/#organization\"}},\
             \"about\":{knows_about_j},\
             \"keywords\":\"{keywords_j}\"{identifier_field}{breadcrumb_ref}\
             }}"
        )
    } else if is_collection {
        let mut items = String::new();
        for (idx, post) in POSTS.iter().enumerate() {
            if idx > 0 {
                items.push(',');
            }
            let r = post.route_for(site_lang);
            let item_url = json_escape(&format!("{CANONICAL_ORIGIN}{}", r.canonical_path));
            let item_name = json_escape(r.title);
            items.push_str(&format!(
                "{{\"@type\":\"ListItem\",\"position\":{},\"name\":\"{item_name}\",\"url\":\"{item_url}\"}}",
                idx + 1
            ));
        }
        format!(
            "{{\
             \"@type\":\"CollectionPage\",\
             \"@id\":\"{url_j}#collection\",\
             \"url\":\"{url_j}\",\
             \"name\":\"{title_j}\",\
             \"description\":\"{desc_j}\",\
             \"inLanguage\":\"{lang_j}\",\
             \"dateModified\":\"{SITE_LASTMOD_DATE}\",\
             \"isPartOf\":{{\"@id\":\"{origin_j}/#website\"}},\
             \"about\":{{\"@id\":\"{origin_j}/#organization\"}},\
             \"primaryImageOfPage\":{{\"@type\":\"ImageObject\",\"url\":\"{og_img_j}\",\"width\":1200,\"height\":630}},\
             \"mainEntity\":{{\"@type\":\"ItemList\",\"itemListElement\":[{items}]}}{breadcrumb_ref}\
             }}"
        )
    } else {
        format!(
            "{{\
             \"@type\":\"WebPage\",\
             \"@id\":\"{url_j}#webpage\",\
             \"url\":\"{url_j}\",\
             \"name\":\"{title_j}\",\
             \"description\":\"{desc_j}\",\
             \"inLanguage\":\"{lang_j}\",\
             \"dateModified\":\"{SITE_LASTMOD_DATE}\",\
             \"isPartOf\":{{\"@id\":\"{origin_j}/#website\"}},\
             \"about\":{{\"@id\":\"{origin_j}/#organization\"}},\
             \"primaryImageOfPage\":{{\"@type\":\"ImageObject\",\"url\":\"{og_img_j}\",\"width\":1200,\"height\":630}}{breadcrumb_ref}\
             }}"
        )
    };

    let breadcrumb_node = if is_root {
        String::new()
    } else {
        let (home_name, home_url, posts_name, posts_url) = match site_lang {
            SiteLang::Th => (
                "หน้าหลัก",
                format!("{CANONICAL_ORIGIN}/th/"),
                "คลังแฟ้มวิจัย",
                format!("{CANONICAL_ORIGIN}{POSTS_INDEX_TH_PATH}"),
            ),
            SiteLang::Zh => (
                "首页",
                format!("{CANONICAL_ORIGIN}/zh/"),
                "研究档案",
                format!("{CANONICAL_ORIGIN}{POSTS_INDEX_ZH_PATH}"),
            ),
            SiteLang::En => (
                "Home",
                format!("{CANONICAL_ORIGIN}/"),
                "Research Dossiers",
                format!("{CANONICAL_ORIGIN}{POSTS_INDEX_EN_PATH}"),
            ),
        };
        let home_name_j = json_escape(home_name);
        let home_url_j = json_escape(&home_url);
        let cur_name_j = json_escape(meta.breadcrumb_label);
        if is_post_detail {
            let posts_name_j = json_escape(posts_name);
            let posts_url_j = json_escape(&posts_url);
            format!(
                ",{{\
                 \"@type\":\"BreadcrumbList\",\
                 \"@id\":\"{url_j}#breadcrumb\",\
                 \"itemListElement\":[\
                   {{\"@type\":\"ListItem\",\"position\":1,\"name\":\"{home_name_j}\",\"item\":\"{home_url_j}\"}},\
                   {{\"@type\":\"ListItem\",\"position\":2,\"name\":\"{posts_name_j}\",\"item\":\"{posts_url_j}\"}},\
                   {{\"@type\":\"ListItem\",\"position\":3,\"name\":\"{cur_name_j}\",\"item\":\"{url_j}\"}}\
                 ]\
                 }}"
            )
        } else {
            format!(
                ",{{\
                 \"@type\":\"BreadcrumbList\",\
                 \"@id\":\"{url_j}#breadcrumb\",\
                 \"itemListElement\":[\
                   {{\"@type\":\"ListItem\",\"position\":1,\"name\":\"{home_name_j}\",\"item\":\"{home_url_j}\"}},\
                   {{\"@type\":\"ListItem\",\"position\":2,\"name\":\"{cur_name_j}\",\"item\":\"{url_j}\"}}\
                 ]\
                 }}"
            )
        }
    };

    let is_audit_page = meta.en_path == "/audit/";
    let service_node = if is_audit_page {
        format!(
            ",{{\
             \"@type\":\"Service\",\
             \"@id\":\"{url_j}#service\",\
             \"name\":\"{title_j}\",\
             \"description\":\"{desc_j}\",\
             \"serviceType\":\"B2B AI Security Audit & Agentic Red-Teaming\",\
             \"url\":\"{url_j}\",\
             \"inLanguage\":\"{lang_j}\",\
             \"provider\":{{\"@id\":\"{origin_j}/#organization\"}},\
             \"areaServed\":[\"TH\",\"SG\",\"MY\",\"ID\",\"SEA\"],\
             \"availableChannel\":{{\"@type\":\"ServiceChannel\",\"serviceUrl\":\"mailto:{contact_j}\"}}\
             }}"
        )
    } else {
        String::new()
    };

    format!(
        "\n  <script type=\"application/ld+json\">{{\"@context\":\"https://schema.org\",\"@graph\":[{org_node},{website_node},{page_node}{service_node}{breadcrumb_node}]}}</script>"
    )
}

/// Emits `robots.txt` allowing search engines & AI crawlers and advertising `sitemap.xml` + `llms.txt`.
pub fn build_robots_txt() -> String {
    format!(
        "# NoHuman Lab ({CANONICAL_ORIGIN}/)\n\
         # LLM-friendly index: {CANONICAL_ORIGIN}/llms.txt\n\
         # Full LLM corpus:    {CANONICAL_ORIGIN}/llms-full.txt\n\
         User-agent: *\n\
         Allow: /\n\
         Sitemap: {CANONICAL_ORIGIN}/sitemap.xml\n"
    )
}

/// Emits bilingual `sitemap.xml` with bidirectional `xhtml:link` `hreflang` annotations.
pub fn build_sitemap_xml() -> String {
    let mut out = String::with_capacity(2400);
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(
        "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" \
         xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for r in &SITE_ROUTES {
        let loc = format!("{CANONICAL_ORIGIN}{}", r.canonical_path);
        let en_href = format!("{CANONICAL_ORIGIN}{}", r.en_path);
        let th_href = format!("{CANONICAL_ORIGIN}{}", r.th_path);
        let zh_href = format!("{CANONICAL_ORIGIN}{}", r.zh_path);
        out.push_str(&format!(
            "  <url>\n\
             \x20   <loc>{loc}</loc>\n\
             \x20   <lastmod>{lastmod}</lastmod>\n\
             \x20   <xhtml:link rel=\"alternate\" hreflang=\"en\" href=\"{en_href}\"/>\n\
             \x20   <xhtml:link rel=\"alternate\" hreflang=\"th\" href=\"{th_href}\"/>\n\
             \x20   <xhtml:link rel=\"alternate\" hreflang=\"zh-Hans\" href=\"{zh_href}\"/>\n\
             \x20   <xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{en_href}\"/>\n\
             \x20 </url>\n",
            lastmod = r.lastmod,
        ));
    }
    out.push_str("</urlset>\n");
    out
}

/// Emits bilingual RFC 4287 Atom `feed.xml` covering both EN and TH research publications.
pub fn build_feed_xml() -> String {
    let mut out = String::with_capacity(2600);
    out.push_str(&format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <feed xmlns=\"http://www.w3.org/2005/Atom\">\n\
         \x20 <title>{SITE_NAME} Research</title>\n\
         \x20 <subtitle>Bounded recursive self-improvement verified by bare-metal silicon and Lean 4 (--trust=0) proofs.</subtitle>\n\
         \x20 <link href=\"{CANONICAL_ORIGIN}/feed.xml\" rel=\"self\" type=\"application/atom+xml\"/>\n\
         \x20 <link href=\"{CANONICAL_ORIGIN}/\" rel=\"alternate\" type=\"text/html\"/>\n\
         \x20 <updated>{SITE_LASTMOD_DATE}T00:00:00Z</updated>\n\
         \x20 <id>{CANONICAL_ORIGIN}/</id>\n\
         \x20 <author><name>{SITE_NAME}</name><uri>{CANONICAL_ORIGIN}/</uri></author>\n"
    ));

    let mut entries: Vec<&crate::ssot::SiteRoute> = SITE_ROUTES
        .iter()
        .filter(|r| r.published_date.is_some())
        .collect();
    entries.sort_by(|a, b| {
        b.published_date
            .unwrap_or("")
            .cmp(a.published_date.unwrap_or(""))
            .then_with(|| a.lang.cmp(b.lang))
            .then_with(|| a.canonical_path.cmp(b.canonical_path))
    });

    for r in entries {
        let pub_d = r.published_date.unwrap_or(SITE_LASTMOD_DATE);
        let url = format!("{CANONICAL_ORIGIN}{}", r.canonical_path);
        let md_url = format!("{CANONICAL_ORIGIN}{}", r.md_path);
        let title_x = xml_escape(r.title);
        let desc_x = xml_escape(r.description);
        out.push_str(&format!(
            "  <entry xml:lang=\"{lang}\">\n\
             \x20   <title>{title_x}</title>\n\
             \x20   <link href=\"{url}\" rel=\"alternate\" type=\"text/html\"/>\n\
             \x20   <link href=\"{md_url}\" rel=\"alternate\" type=\"text/markdown\"/>\n\
             \x20   <id>{url}</id>\n\
             \x20   <published>{pub_d}T00:00:00Z</published>\n\
             \x20   <updated>{lastmod}T00:00:00Z</updated>\n\
             \x20   <summary>{desc_x}</summary>\n\
             \x20 </entry>\n",
            lang = r.lang,
            lastmod = r.lastmod,
        ));
    }

    out.push_str("</feed>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::{
        build_feed_xml, build_robots_txt, build_scholar_meta_tags, build_sitemap_xml,
        format_same_as_json, json_escape,
    };
    use crate::pages_shell::PageMeta;
    use crate::posts_catalog::{POST_01, POST_03};
    use crate::ssot::{CANONICAL_ORIGIN, ROUTE_CHRONICLE_EN, ROUTE_HOME_EN, SITE_ROUTES};

    #[test]
    fn scholar_meta_tags_emit_only_on_research_dossiers() {
        let p3_en = PageMeta::from_route(&POST_03.route_en);
        let url_en = format!("{CANONICAL_ORIGIN}{}", POST_03.route_en.canonical_path);
        let tags_en = build_scholar_meta_tags(&p3_en, &url_en);
        assert!(tags_en.contains("name=\"citation_title\""));
        assert!(tags_en.contains("name=\"citation_author\" content=\"NoHuman Lab\""));
        assert!(tags_en.contains("name=\"citation_publication_date\" content=\"2026/12/03\""));
        assert!(tags_en.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-03\""));
        assert!(tags_en.contains("name=\"citation_technical_report_institution\" content=\"NoHuman Lab\""));
        assert!(tags_en.contains("name=\"citation_language\" content=\"en\""));
        assert!(tags_en.contains(&format!("name=\"citation_public_url\" content=\"{url_en}\"")));

        let p1_th = PageMeta::from_route(&POST_01.route_th);
        let url_th = format!("{CANONICAL_ORIGIN}{}", POST_01.route_th.canonical_path);
        let tags_th = build_scholar_meta_tags(&p1_th, &url_th);
        assert!(tags_th.contains("name=\"citation_publication_date\" content=\"2026/11/24\""));
        assert!(tags_th.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-01\""));
        assert!(tags_th.contains("name=\"citation_language\" content=\"th\""));

        let p1_zh = PageMeta::from_route(&POST_01.route_zh);
        let url_zh = format!("{CANONICAL_ORIGIN}{}", POST_01.route_zh.canonical_path);
        let tags_zh = build_scholar_meta_tags(&p1_zh, &url_zh);
        assert!(tags_zh.contains("name=\"citation_publication_date\" content=\"2026/11/24\""));
        assert!(tags_zh.contains("name=\"citation_technical_report_number\" content=\"NHL-TR-2026-01\""));
        assert!(tags_zh.contains("name=\"citation_language\" content=\"zh\""));

        let home_meta = PageMeta::from_route(&ROUTE_HOME_EN);
        assert!(build_scholar_meta_tags(&home_meta, "https://nohumanlab.com/").is_empty());

        let chr_meta = PageMeta::from_route(&ROUTE_CHRONICLE_EN);
        assert!(build_scholar_meta_tags(&chr_meta, "https://nohumanlab.com/chronicle/").is_empty());
    }

    #[test]
    fn format_same_as_json_omits_none_and_escapes_script_breakout() {
        let omitted = format_same_as_json(&[
            Some("https://github.com/nohumanlab"),
            None,
            Some("https://x.com/NoHumanLabAI"),
        ]);
        assert_eq!(
            omitted,
            "\"https://github.com/nohumanlab\",\"https://x.com/NoHumanLabAI\""
        );
        assert!(!omitted.contains("huggingface"));
        assert!(!omitted.contains(",,"));
        assert!(format_same_as_json(&[None, None]).is_empty());
        let escaped = format_same_as_json(&[Some("https://example.com/</script>")]);
        assert!(!escaped.contains("</script>"));
        assert!(escaped.contains("\\u003c/script\\u003e"));
    }

    #[test]
    fn format_same_as_json_handles_facebook_none_and_ssot_five_channels() {
        let without_fb = format_same_as_json(&[
            Some(crate::ssot::GITHUB_ORG_URL),
            crate::ssot::HUGGINGFACE_ORG_URL,
            crate::ssot::LINKEDIN_COMPANY_URL,
            crate::ssot::X_PROFILE_URL,
            None,
        ]);
        assert!(!without_fb.contains("facebook"));
        assert!(!without_fb.ends_with(','));
        let full = format_same_as_json(&crate::ssot::OFFICIAL_SAME_AS_URLS);
        assert!(full.contains("\"https://www.facebook.com/nohumanlab\""));
    }

    #[test]
    fn json_escape_neutralizes_script_breakout() {
        let escaped = json_escape("</script><tag>&\"\\");
        assert!(!escaped.contains('<'));
        assert!(!escaped.contains('>'));
        assert!(!escaped.contains('&'));
        assert!(escaped.contains("\\u003c/script\\u003e"));
    }

    #[test]
    fn sitemap_emits_bidirectional_xhtml_hreflang_for_all_routes() {
        let xml = build_sitemap_xml();
        let expected = SITE_ROUTES.len();
        assert!(xml.contains("xmlns:xhtml=\"http://www.w3.org/1999/xhtml\""));
        assert_eq!(xml.matches("<url>").count(), expected);
        assert_eq!(xml.matches("hreflang=\"en\"").count(), expected);
        assert_eq!(xml.matches("hreflang=\"th\"").count(), expected);
        assert_eq!(xml.matches("hreflang=\"zh-Hans\"").count(), expected);
        assert_eq!(xml.matches("hreflang=\"x-default\"").count(), expected);
    }

    #[test]
    fn feed_and_robots_cover_trilingual_endpoints() {
        let feed = build_feed_xml();
        let expected_entries = SITE_ROUTES.iter().filter(|r| r.published_date.is_some()).count();
        assert!(feed.contains("xml:lang=\"en\""));
        assert!(feed.contains("xml:lang=\"th\""));
        assert!(feed.contains("xml:lang=\"zh-Hans\""));
        assert_eq!(feed.matches("<entry ").count(), expected_entries);
        assert!(feed.contains("type=\"text/markdown\""));

        let robots = build_robots_txt();
        assert!(robots.contains("Allow: /"));
        assert!(robots.contains("Sitemap: https://nohumanlab.com/sitemap.xml"));
        assert!(robots.contains("/llms.txt"));
    }
}
