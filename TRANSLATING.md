# Translating Solar Realms Elite

The remake shows every text from a catalog, so the game can be played in
any language that has one. Catalogs use [Project Fluent](https://projectfluent.org/),
a format made for translators: plain text files, one message per line,
with room for grammar such as plural forms. You do not need to know Rust
to translate.

## How the texts are organized

```
data/locale/
├── original/          Amit Patel's wording (SRE 0.994b), the default
│   └── en/sre.ftl
└── rewritten/         our own wording of the same messages
    └── en/sre.ftl
```

There are two **text sets**. `original` keeps the 1995 game's wording,
`rewritten` says the same things in our own words; a build of the game
uses one of them. You can translate either set, or both. Each language
gets its own folder next to `en`, named by its language code: `fr`,
`de`, `pt-BR`, `es-419`, ...

A translation does not have to be complete. Any message it lacks is shown
in English, so a partial translation is already useful and can grow over
time.

## Adding a language

1. Copy the English catalog of the set you translate, for example:

   ```
   mkdir data/locale/original/fr
   cp data/locale/original/en/sre.ftl data/locale/original/fr/sre.ftl
   ```

2. Translate the text to the right of each `=`. Keep everything else:

   ```
   production-taxes = You collect { $credits } credits in taxes.
   ```

   becomes

   ```
   production-taxes = Vous percevez { $credits } crédits d'impôts.
   ```

   - **Message ids** (`production-taxes`) stay in English: the game finds
     the text by its id.
   - **Variables** (`{ $credits }`, `{ $galaxy }`, ...) are filled by the
     game. Keep their names, put them where your grammar needs them, and
     leave out one you do not need. Numbers come already highlighted and
     formatted, and names already highlighted.
   - **Spaces at the start or end** of a text are written as
     `{ " " }`, because Fluent trims plain spaces there:
     `list-pair = { " " }and{ " " }`.
   - **Comments** start with `#` (one message), `##` (a section) or
     `###` (the whole file). Update the `###` header to name your
     language.

3. **Plural forms.** Messages that depend on a number choose a form with a
   selector:

   ```
   status-protection-left =
       { $turns ->
           [one] You have { $turns } turn of protection left.
          *[other] You have { $turns } turns of protection left.
       }
   ```

   Use the plural categories of your language (`zero`, `one`, `two`,
   `few`, `many`, `other`), listed in the
   [CLDR plural rules](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html).
   The variant marked `*` is the default and is required. A language
   without plurals can write a single text instead of the selector.

4. **Keys the player presses** are fixed by the game: keep `Y` and `N` in
   `[Y/n]`, the digits and letters between brackets in the menus
   (`[4] Play SRE!`), and `K`, `M` and `>` in the amount hint. Translate
   the words around them.

5. **Width.** The game runs in an 80-column terminal; keep a translated
   line about as long as the English one.

The [Fluent syntax guide](https://projectfluent.org/fluent/guide/) explains
the rest of the format, which the English catalogs barely use.

## Checking your work

The tests read every catalog and report a syntax error, a message that
does not exist in English, or a variable the game does not provide:

```
cargo test -p sre-ui
```

To see the game in your language (once the `sre` program is in place;
the remake is being written), build it and run it with your locale, for
example `LANGUAGE=fr cargo run`, or `LANG=fr_FR.UTF-8`. The game reads
`LANGUAGE`, `LC_ALL`, `LC_MESSAGES` and `LANG`, in that order, and falls
back from a regional variant to the language (`fr_CA` → `fr`), then to
English. A build with the `rewritten` set: `cargo run --features
sre-ui/rewritten-text`.

## Sending it

Open a pull request with your `sre.ftl` file. If you cannot use git, attach
the file to a new issue instead. Corrections to an existing translation are
welcome the same way.

When the game gains new messages, they are added to the English catalogs
first; until a translator adds them, they show in English. To find what is
missing in your language, compare your file's message ids with the English
one's.
