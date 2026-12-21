# מנוע החיפוש של אוצריא

<!-- code-atlas-live-sync-20261221 -->
## קטלוג חי לענף הנוכחי (`sqc/engine-maktabah-20261213-4af3`)

- **מאגר:** `davidpovarsky/otzaria_search_engine` · **ענף:** `sqc/engine-maktabah-20261213-4af3` · **בסיס מסונכרן:** `31d7b3440111` · **תאריך סנכרון:** `2026-12-21`
- **סה״כ נתיבים במעקב (אחרי ניקיון):** `462` · **תיקיות קוד:** `34`
- **קבצי הקטלוג החי:** [תיקיות מימוש](.github/code-atlas/current/MODULES.md) · [עץ מלא](.github/code-atlas/current/TREE.txt) · [מפתח נתיבים](.github/code-atlas/current/paths.tsv) · [הצהרות קוד](.github/code-atlas/current/symbols.tsv)
- **כללי נקיות וראיות:** [`EVIDENCE_ARCHIVE.md`](EVIDENCE_ARCHIVE.md) · [`.github/workflows/evidence-hygiene-guard.yml`](.github/workflows/evidence-hygiene-guard.yml)

### עץ ברמה העליונה (sqc/engine-maktabah-20261213-4af3)

```text
  .clineignore
  .gitattributes
  .githooks/  (1)
  .github/  (11)
  .gitignore
  .metadata
  AGENTS.md
  API_DOCUMENTATION.md
  CHANGELOG.md
  CLAUDE.md
  CODE_ATLAS.md
  EVIDENCE_ARCHIVE.md
  LICENSE
  MAGIC_DICTIONARY_INTEGRATION.md
  README.md
  analysis_options.yaml
  doc/  (13)
  example/  (122)
  flutter_rust_bridge.yaml
  hook/  (1)
  lib/  (19)
  pubspec.yaml
  rust/  (236)
  test/  (19)
  test_driver/  (1)
  tool/  (23)
```

### התפלגות נתיבים (sqc/engine-maktabah-20261213-4af3)

| סוג משוער | כמות | דוגמאות |
|---|---:|---|
| מימוש | 145 | `example/ios/Runner/AppDelegate.swift` · `example/ios/Runner/Runner-Bridging-Header.h` |
| משאבים ונכסים | 129 | `.clineignore` · `.gitattributes` |
| בדיקות | 84 | `example/ios/RunnerTests/RunnerTests.swift` · `example/macos/RunnerTests/RunnerTests.swift` |
| בנייה וכלים | 42 | `.github/workflows/evidence-hygiene-guard.yml` · `.github/workflows/format-check.yml` |
| שירותים וליבה | 33 | `example/android/app/src/main/kotlin/com/example/search_engine_example/MainActivity.kt` · `lib/otzaria_search_engine.dart` |
| תיעוד | 22 | `AGENTS.md` · `API_DOCUMENTATION.md` |
| מודלים וחוזים | 6 | `rust/core/validation/2026-11-07-rebase/host-contracts-semantic-integration.log.gz` · `rust/core/validation/2026-11-07-rebase/host-contracts.log.gz` |
| מסכים וממשק | 1 | `example/ios/Runner/Base.lproj/LaunchScreen.storyboard` |
<!-- /code-atlas-live-sync-20261221 -->

[תיקיות מימוש](.github/code-atlas/MODULES.md) · [עץ מלא](.github/code-atlas/TREE.txt) · [מפתח נתיבים](.github/code-atlas/paths.tsv) · [הצהרות נבחרות](.github/code-atlas/symbols.tsv)

**בחירת גרסה** · המדריך להלן מתייחס לענף ברירת המחדל `refactor`. לפני עריכה השוו את ענף העבודה ואת מזהה הגרסה. המפה מתעדת את מבנה הפרויקט ואינה מעניקה הרשאות כתיבה.

**davidpovarsky/otzaria_search_engine** · [עץ הגרסה](https://github.com/davidpovarsky/otzaria_search_engine/tree/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/) · 378 נתיבים

`refactor` · `44e5034c51f8ca8043fbe1bb392dc544ffbd815f`

מקור ההשוואה — [Otzaria/otzaria_search_engine](https://github.com/Otzaria/otzaria_search_engine/tree/14ebd78c2e357dd459ec3facc8f2a31ce5801cea) · 14ebd78c2e357dd459ec3facc8f2a31ce5801cea

## משימה לדוגמה · הוספת שדה לתוצאת חיפוש

| תפקיד | מקום בעץ | דוגמה או הצהרה | השוואת הדוגמה |
|---|---|---|---|
| ממשק Dart | [`lib/otzaria_search_engine.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/lib/otzaria_search_engine.dart) | ↩  | נתיב משותף שהשתנה |
| גבול ה־API | [`rust/src/api`](https://github.com/davidpovarsky/otzaria_search_engine/tree/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/api) | [`rust/src/api/mod.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/api/mod.rs)  | נתיב משותף שהשתנה |
| מסמכים | [`rust/src/doc_store.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/doc_store.rs) | ↩ [derived_segment](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/doc_store.rs#L18) | זהה למקור |
| בדיקות מנוע | [`rust/tests`](https://github.com/davidpovarsky/otzaria_search_engine/tree/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/tests) | [`rust/tests/repo_hygiene.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/tests/repo_hygiene.rs) [no_trailing_whitespace_in_rust_sources](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/tests/repo_hygiene.rs#L20) | זהה למקור |

זהו את מקור מחולל הגשר לפני שינוי הקוד המופק. בדקו סדר תוצאות, טווח הדגשה וקריאת אינדקס קיים.

## איפה משלבים שינוי

| תפקיד | מקום בעץ | דוגמה או הצהרה | השוואת הדוגמה |
|---|---|---|---|
| הדגשה | [`rust/src/display_highlight.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/display_highlight.rs) | ↩ [DisplayHighlight](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/display_highlight.rs#L29) | נתיב משותף שהשתנה |
| סדר ספרים | [`rust/src/book_order.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/book_order.rs) | ↩ [OrderFile](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/book_order.rs#L61) | זהה למקור |
| חיפוש בין שורות | [`rust/src/cross_line.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/cross_line.rs) | ↩ [is_marker_char](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/cross_line.rs#L82) | נתיב משותף שהשתנה |
| גישור | [`lib/src/rust`](https://github.com/davidpovarsky/otzaria_search_engine/tree/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/lib/src/rust) | [`lib/src/rust/api/benchmark.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/lib/src/rust/api/benchmark.dart) [RegexBenchmarker](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/lib/src/rust/api/benchmark.dart#L13) | זהה למקור |
| שילוב בבנייה | [`hook/build.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/hook/build.dart) | ↩  | זהה למקור |

הטבלה מתארת סדר בדיקה מומלץ. הדוגמאות בתיקיות הן נקודות עיון. התאימו את השינוי למחלקה או לממשק הקיימים לאחר בדיקת הקריאות והבעלות.

## לפני כתיבה ובדיקות

1. בדקו את הענף ואת השינויים המקומיים. קראו את הוראות המאגר והוראות התיקיות החלות על הקובץ. 
2. השוו את שורות היעד למקור ולהיסטוריה. שמרו את קוד המקור ואת החוזים הקיימים. הרחבה מקומית שייכת לשכבת הפורק. נתיב חדש או שונה אינו הוכחת בעלות.
3. ודאו שהקובץ נכלל ביעד, בחבילה או ברישום הנכון. [`rust/Cargo.toml`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/Cargo.toml) · [`rust/core/Cargo.toml`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/core/Cargo.toml) · [`example/ios/Runner.xcodeproj/project.pbxproj`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/example/ios/Runner.xcodeproj/project.pbxproj) · [`example/macos/Runner.xcodeproj/project.pbxproj`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/example/macos/Runner.xcodeproj/project.pbxproj)
4. התחילו בבדיקה הקרובה לפעולה, שחזרו את המקרה המקורי והוסיפו מקרה גבול. [`rust/tests`](https://github.com/davidpovarsky/otzaria_search_engine/tree/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/tests) · [`test/semantic_ffi_test.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/test/semantic_ffi_test.dart) · [`test/any_order_ffi_test.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/test/any_order_ffi_test.dart) · [`test/cross_line_ffi_test.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/test/cross_line_ffi_test.dart) · [`test/pdf_book_bytes_ffi_test.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/test/pdf_book_bytes_ffi_test.dart)
5. ודאו שההפרש כולל רק את השינוי שלכם. תעדו גרסה, קבצים ובדיקות בפועל.

```sh
git status --short --branch
git rev-parse HEAD
git log -5 --oneline -- "lib/otzaria_search_engine.dart"
git diff --check
```

## עץ ברמה העליונה

```text
  .githooks/  (1)
  .github/  (6)
  example/  (122)
  hook/  (1)
  lib/  (16)
  rust/  (197)
  test/  (13)
  test_driver/  (1)
  tool/  (9)
```

## אינדקס לפי שמות ונתיבים

| סוג משוער | כמות | דוגמאות |
|---|---:|---|
| בנייה וכלים | 39 | [`analysis_options.yaml`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/analysis_options.yaml) · [`flutter_rust_bridge.yaml`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/flutter_rust_bridge.yaml) |
| מימוש נוסף | 83 | [`hook/build.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/hook/build.dart) · [`lib/otzaria_search_engine.dart`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/lib/otzaria_search_engine.dart) |
| בדיקות | 95 | [`rust/tests/repo_hygiene.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/tests/repo_hygiene.rs) · [`rust/tests/pr45_qa_matrix.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/tests/pr45_qa_matrix.rs) |
| שירותים וגישור | 9 | [`rust/src/api/mod.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/api/mod.rs) · [`rust/src/api/benchmark.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/api/benchmark.rs) |
| מצב ובקרים | 1 | [`rust/src/doc_store.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/doc_store.rs) |
| אחסון ונתונים | 3 | [`rust/src/page_cache.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/page_cache.rs) · [`rust/src/sqlite_host.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/sqlite_host.rs) |
| מסכים ותצוגה | 1 | [`rust/src/pdf_layout.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/pdf_layout.rs) |
| רכיבי ממשק | 1 | [`rust/src/section_scope.rs`](https://github.com/davidpovarsky/otzaria_search_engine/blob/44e5034c51f8ca8043fbe1bb392dc544ffbd815f/rust/src/section_scope.rs) |

העץ משקף את גרסת המקור שלפני הוספת המדריך. הסיווג האוטומטי הוא כלי איתור. סימוני ההצהרות נלקחו מסריקה טקסטואלית של קובצי מפתח לפי מזהה Git. היקף הבדיקות במדריך הוא המלצה בלבד.
