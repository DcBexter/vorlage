# Entwickeln

Rust kommt über [rustup](https://rustup.rs), die Version steht in `rust-toolchain.toml`.

```
cargo run            # starten
cargo test           # Tests
cargo fmt
cargo clippy --all-targets -- -D warnings
```

Für Bilder der Oberfläche: `mein-tool --screenshot bild.png`.

## Gemeinsame Bausteine

Vieles kommt aus [rust-bausteine](https://github.com/DcBexter/rust-bausteine) und ist in allen Programmen gleich:

- **`look`:** [Farben, Schriften, Abstände und Knöpfe](https://github.com/DcBexter/rust-bausteine/tree/main/crates/egui-look). Ein Test meldet Farben und Abstände, die nicht von dort kommen.
- **`settings`:** [Einstellungen sicher laden und speichern](https://github.com/DcBexter/rust-bausteine/tree/main/crates/app-settings)
- **`update`:** [Updates, Zurückrollen und Über-Fenster](https://github.com/DcBexter/rust-bausteine/tree/main/crates/egui-app-update)

Fehler darin werden dort behoben. Neue Versionen bringt Renovate als PR hierher.

## Prüfungen

- **CI** (`.github/workflows/ci.yml`): Format, Clippy und Tests auf Windows und Linux, bei jedem PR und Push auf `main`.
- **Gemeinsamer Ablauf**: Die Schritte von CI und Release stehen in [rust-bausteine](https://github.com/DcBexter/rust-bausteine/tree/main/ablauf), auch der gemeinsame Teil des Setups. Hier steht nur, was Mein Tool eigen ist, der Rest wird dort geändert.
- **Renovate** sammelt Updates einmal im Monat. Sicherheitsupdates und neue Versionen der gemeinsamen Teile kommen sofort.

## Release

`version` in `Cargo.toml` erhöhen, `cargo check` ausführen (aktualisiert `Cargo.lock`), die Neuerungen in `packaging/neuerungen.md` unter „## Neu in X.Y.Z“ und „## New in X.Y.Z“ beschreiben und per PR nach `main` bringen. **Mit dem Merge geht die Version hinaus**, der Tag entsteht dabei von selbst.

`release.yml` testet, baut, installiert und entfernt jedes Paket und veröffentlicht. Von Hand gestartet macht der Workflow dasselbe ohne Veröffentlichung: `gh workflow run release.yml --ref <Branch>`.
