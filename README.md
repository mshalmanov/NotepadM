# NotepadM

Кроссплатформенный текстовый редактор для Windows, Linux и macOS на **Rust + egui**.

Проект начинался как Java-приложение (Swing, затем JavaFX) и переписан на Rust —
история этого пути сохранена в ветках репозитория. Дальнейшие изменения описаны
в журнале разработки ([docs/dev-log.md](docs/dev-log.md)).

## Возможности

- вкладки с признаком несохранённых изменений и защитой от потери данных
  (подтверждение при закрытии вкладки и выходе);
- подсветка синтаксиса по расширению файла (Java, C/C++, C#, JavaScript,
  TypeScript, Python, Go, Rust, HTML, CSS, JSON, Markdown и другие);
- поиск и замена (Ctrl+F): «Найти далее», «Заменить», «Заменить все»,
  учёт регистра;
- нумерация строк и строка состояния (позиция курсора, выделение, число строк
  и символов, язык);
- панель инструментов, меню и горячие клавиши (Ctrl+N/O/S/F).

## Сборка и запуск

Нужен [Rust](https://rustup.rs) (стабильный канал):

```
cargo run                # сборка и запуск (debug)
cargo build --release    # оптимизированный бинарник: target/release/notepadm(.exe)
```

На Linux дополнительно:
`sudo apt-get install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev`.

## Разработка

```
cargo test                                    # юнит-тесты
cargo clippy --all-targets -- -D warnings     # линтер
```

CI (GitHub Actions) на каждый push в ветку `rust-dev` запускает линтер, тесты
и release-сборку под Windows / Linux / macOS.

Документация — в папке [docs/](docs/): журнал разработки (dev-log.md),
актуальная архитектура (architecture.md), план (todo.md).
Вся документация ведётся на русском языке.

## Лицензия

GNU GPL v2 или новее — см. [LICENSE](LICENSE).
