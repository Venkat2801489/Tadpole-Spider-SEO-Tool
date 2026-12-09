# Mechanics (Screaming Frog SEO Spider 18.2 -> Tadpole Spider)

## Where the logic lives
- Native launcher `_main` @ 0x100001494 (read with native_function_pseudocode): only builds a shell command to `<bundle>/universalJavaApplicationStub` and runs it with `system`. No SEO logic.
- All real logic is in `Contents/Java/ScreamingFrogSEOSpider.jar` (obfuscated Java, 1466 classes under seo/spider). Read with javap bytecode dumps (Vineflower was not installed). Addresses below are class + bytecode offset.

## Values found in the jar
| Rule | Value | Source |
|---|---|---|
| Title min / max chars | 30 / 60 | seo.spider.config.SpiderFilterWatermarkConfig.<init> @ +27, +33 |
| Title min pixels | 200 | same, +9 |
| Title max pixels | 561 (desktop preview) | seo.spider.serps.f static init @ +11 |
| Description min / max chars | 70 / 155 | SpiderFilterWatermarkConfig.<init> @ +57, +63 |
| Description min pixels | 400 | same, +39 |
| Description max pixels | 985 (desktop preview) | seo.spider.serps.f static init @ +23 |
| Mobile preview widths | 583 / 226 / 1020 | seo.spider.serps.f static init (not used) |
| URL max chars | 115 | SpiderFilterWatermarkConfig.<init> @ +88 |
| H1 / H2 max chars | 70 / 70 | same, +94, +100 |
| Image max size | 100 KB | same, +106 |
| Image alt max chars | 100 | same, +112 |
| High external outlinks 10, high internal outlinks 1000, high crawl depth 3, low content 200 words | | same (not built) |
| Max threads | 5 | seo.spider.config SpiderConfig <init> @ +92 |
| Response timeout | 20 s | same, +102 |
| Max redirects to follow | 10 | same, +133 (we report redirects, not follow them) |
| Max URL length to crawl / limit | 2000, off | same, +144, +140 |
| Max folder depth / limit | 5, off | same, +156, +151 |
| Max links per URL | 10000 | same, +367 |
| Max page size | 50,000,000 bytes | same, +374 |
| Crawl external links | on | same, +51 |
| Respect noindex / canonical (obey) | off | same, +123, +128 |
| Preset user agents | Googlebot desktop/smartphone, Bingbot, own name | seo.spider.util (string constants, line ~99509 of dump) |

## Still estimated
- Pixel width = chars * 9.35. The original measures real font glyph widths in seo.spider.serps.SERPHelpers (not reproduced).
- Default user agent text: original is built by seo.spider.util.y.e(); ours is "Tadpole Spider/1.0" (own name).
- Max URLs per crawl (5000): our own safety cap.

## Crawl behaviour (own design, from tab/filter names in the translations file)
Same-host pages followed via a/img/link/script; externals checked by HEAD; robots.txt `User-agent: *` Disallow honoured; redirects reported.

## Added in the full-features pass
- Tabs: Internal, External, Issues, Security, Response Codes, URL, Page Titles, Meta Description, H1, H2, Images, Canonicals, Directives, Content, Hreflang, Pagination, Structured Data, Sitemaps, AMP, Validation, Custom Search, Custom Extraction (names/filters from the translations file, tab.*.filter.*).
- Issues tab: columns Issue Name, Issue Type, Issue Priority, URLs, % of Total, plus Description and How To Fix (labels from overviewpanel.issues.*; types Issue/Warning/Opportunity and priorities High/Medium/Low from problem.type.* and problem.priority.*). Which type/priority each issue gets is ESTIMATED (the original keeps it in obfuscated enums); descriptions/fixes are written fresh.
- Redirect chain = more than one redirect hop; loop = chain returns to start (own logic).
- Low content = fewer than 200 words (SpiderFilterWatermarkConfig mLowContentWordCount, +118).
- Exact duplicates = identical visible-text hash. Orphan = in sitemap with 0 inlinks.
- Modes: Spider and List. Sitemap discovery from robots.txt "Sitemap:" and /sitemap.xml.
- User-agent presets use the Googlebot/Bingbot strings found in the jar (seo.spider.util, string constants).

## Second pass: structure taken from the original's text resources
- Menus (menu.* keys): File (New, Open, Open Recent, Save, Save As, Export, Import, Configuration > Load / Save Current as Default / Clear Default, Scheduling, Exit), Edit (Find), View, Mode (Spider, List, SERP, Compare), Configuration, Bulk Export, Reports, Sitemaps (XML, Images), Visualisations (Crawl Tree Graph, Directory Tree Graph, Force-Directed Crawl Diagram, Force-Directed Directory Tree Diagram, Inlink Anchor Text and Body Text word clouds), Crawl Analysis (Start/Stop/Configure), Help.
- Configuration pages (configuration.* keys): Spider (Crawl, Extraction, Limits, Rendering, Advanced, Preferences), Content (Area, Duplicates, Spelling & Grammar), robots.txt, URL Rewriting, CDNs, Include, Exclude, Speed (Max Threads, Limit URL/s), User-Agent, HTTP Header, Custom (Search, Extraction), API Access, Authentication, System (proxy etc.). Configuration is locked while crawling (menu.configuration.locked.tooltip).
- Defaults found in SpiderConfig.<init> (jar): crawl external links on, threads 5, timeout 20 s, 10 redirects, max URL length 2000 (limit off), folder depth 5 (limit off), links per URL 10000, page 50,000,000 bytes, crawl total 5,000,000, always-follow-redirects off, respect noindex off, respect canonical off, robots mode "respect".
- Not built (needs online services, dictionaries or a browser engine): JavaScript rendering, Spelling & Grammar, API Access integrations, Scheduling, screenshots, cookies storage, XPath extraction, custom link positions.
- Own additions (estimated): Link Score = PageRank (15 iterations, 0.85 damping) scaled to 100; near duplicates = 64-bit simhash of word trigrams, similarity = 1 - hamming/64; link position = nearest nav/header/footer/aside ancestor; Flesch reading ease from vowel-group syllables.

## Third pass: Tadpole-only features (own design, estimated; not from the original)
- SEO health score = 100 - sum(weight x sqrt(share of HTML pages affected)); weights Issue 12/8/5, Warning 6/4/2, Opportunity 3/2/1 for High/Medium/Low. Grades: A 90+, B 80+, C 65+, D 50+, F below.
- Impact (action-plan order) = weight x share of URLs affected.
- Crawl efficiency = indexable 200 HTML pages / internal URLs fetched.
- New checks: Social (og:title/description/image, twitter:card), Links (to broken URLs, to redirects, one or no internal inlinks), Content (Flesch < 40 with 100+ words, top word > 5% of 100+ words, title words absent from H1), Validation (heading levels skipped), Structured Data (schema types).
- Issues moved from a main tab into the right panel next to Overview and Site Structure.
- Verification: `cargo test` (9 tests) and `--selftest <folder>` (runs every export/report, save/open/compare, all six visualisations).
