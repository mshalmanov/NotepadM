# NotepadM

Учебный текстовый редактор с вкладками и подсветкой синтаксиса для Windows,
Linux и macOS. Написан на **Rust** с интерфейсом на [egui](https://github.com/emilk/egui);
это порт прежней версии на Java (JavaFX).

## Возможности

- вкладки с отметкой `*` у несохранённых и вопросом о сохранении при закрытии;
- подсветка синтаксиса по расширению файла: Java, C, C++, C#, JavaScript,
  TypeScript, Python, Go, Rust, Kotlin, Swift, PHP, Ruby, Perl, Lua, R, SQL, HTML,
  XML, CSS, JSON, YAML, INI, Markdown, Shell, PowerShell, Batch;
- поиск и замена, в том числе «Заменить все»;
- отмена и повтор, работа с буфером обмена;
- нумерация строк и строка состояния (позиция, выделение, число строк и символов,
  язык).

## Горячие клавиши

| Клавиши | Действие |
|---|---|
| Ctrl+N | новый файл |
| Ctrl+O | открыть |
| Ctrl+S | сохранить |
| Ctrl+F | найти и заменить |
| Ctrl+Z / Ctrl+Y | отменить / повторить |
| Ctrl+X / Ctrl+C / Ctrl+V | вырезать / копировать / вставить |

## Сборка и запуск

Нужен [Rust](https://rustup.rs) (стабильный канал).

```
cargo run --release      # собрать и запустить
cargo build --release    # бинарник: target/release/notepadm(.exe)
```

На Linux сначала установите системные библиотеки:

```
sudo apt-get install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
```

## Ограничения

- файлы читаются и сохраняются только в UTF-8;
- поиск без учёта регистра не работает для кириллицы;
- кнопки Bold, Italic и Underline неактивны.

## Разработка

```
cargo test
cargo clippy --all-targets -- -D warnings
```

Документация: [архитектура](docs/architecture.md), [журнал разработки](docs/dev-log.md),
[план](docs/todo.md).

## Автор и лицензия

Marat Shalmanov. GNU GPL версии 2 или новее, текст в файле [LICENSE](LICENSE).
