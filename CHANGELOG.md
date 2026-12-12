# Changelog

All notable changes to Variance are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Variance runs in the browser, with nothing to install: <https://maximedeprince.github.io/variance/app/?demo>.
  Files are opened from the computer or dropped on the page, saved as downloads, and never sent
  anywhere. Running the checks in R or Python, automatic backups and printing stay in the
  desktop version.
- `--lang en|fr` option at startup (`?lang=fr` in the browser).

### Security

- Updated `serde_json` to 1.0.157 (RUSTSEC-2026-0649, 0650 and 0659). Variance does not use the
  features these advisories are about.

## [0.3.0] - 2026-12-05

### Added

- macOS packages (Apple Silicon and Intel `.dmg`) and a Linux package (x86_64 `.tar.gz` with a
  desktop launcher) next to the Windows ones. The checks now run on Windows, macOS and Linux.
- **Check in Python**: every analysis (all 49) can be verified by an independent NumPy / SciPy
  script, run from Variance or saved with its data.
- French interface, switched live from **View › Language** or the preferences. It follows the
  system language by default.
- SuperPlot (nested replicates) and raincloud graph types.
- Journal figure presets (Nature, Science, Cell, PNAS, PLOS) and **Copy Methods**, a
  statistical analysis paragraph for manuscripts.
- Command Palette (**Ctrl+K**, **⌘K** on macOS) and an opt-in check for new versions.
- Import of the graph sheets linked to the imported tables of `.prism` archives.
- Citation metadata (`CITATION.cff`); the release notes give the Zenodo DOI.
- `--zoom` option of the screenshot mode.

### Changed

- Copy Methods writes from the options an analysis ran with and from its results.
- Journal presets use the text sizes of each journal's artwork guidelines.
- The guide opens in the language of the interface, and the French guide names the French menus.
- The README screenshots and demo animation show the current interface.

### Fixed

- The Kolmogorov-Smirnov P value is reported as two-tailed whatever the tails option.
- R scripts find the same root of an implicit equation as Variance.
- The update check ranks a stable version above its pre-releases.
- The Prism import summary counts the graph sheets it skips.

### Security

- On Windows, a name containing a typographic quote (’) could end the PowerShell literal used
  to open or print a file, and the rest of the name ran as a command. Such quotes are now
  escaped.
- A line break in a sheet, column or equation name could turn the rest of the name into code in
  the R and Python scripts that Variance runs. Names now stay on their comment line.
- A crafted `.xls`, `.xlsb` or `.ods` file could crash Variance or exhaust its memory on import
  ([RUSTSEC-2026-0628](https://rustsec.org/advisories/RUSTSEC-2026-0628)). Variance now reads
  spreadsheets with calamine 0.39.

### Known issues

- On macOS, double-clicking a `.var` file in the Finder does not open it: use **File › Open**
  or drag the file onto the Variance window.

## [0.2.0] - 2026-12-02

### Added

- Import of Prism files (`.prism`, `.prismt`, `.pzfx`): data tables and info sheets, with a
  guided summary.
- A guide chapter on moving from Prism to Variance, in English and French.
- Create Graphs dialog with suggestions from the data, selective import of sheets and
  spreadsheet worksheets, and drag-and-drop of files onto the window.

### Changed

- The Start window lists recent files in a menu next to Open.

### Fixed

- Ctrl+wheel and trackpad pinch zoom on graph and layout canvases.

## [0.1.1] - 2026-11-30

### Fixed

- Mann-Whitney test and R verification issues reported on 0.1.0.

## [0.1.0] - 2026-11-29

First public release.

[Unreleased]: https://github.com/maximedeprince/variance/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/maximedeprince/variance/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/maximedeprince/variance/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/maximedeprince/variance/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/maximedeprince/variance/releases/tag/v0.1.0
