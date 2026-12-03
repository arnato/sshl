# sshl

Показує хости з `~/.ssh/config` у зручній для читання таблиці з інтерактивним вибором для швидкого підключення. Написано на Rust, кросплатформний (Windows, Linux, macOS).

100% vibecoded з Claude.

## Використання

| Команда | Дія |
|---|---|
| `sshl` | Банер, таблиця хостів та інтерактивний вибір |
| `sshl -l`, `sshl --list` | Лише таблиця (підходить для конвеєрів) |
| `sshl <alias>` | Підключається безпосередньо до `<alias>` (виконує `ssh <alias>`) |
| `sshl --raw` | Виводить файл конфігурації без змін |
| `sshl -c <file>`, `--config <file>` | Використовує інший файл конфігурації замість `~/.ssh/config` |
| `sshl -h`, `sshl -V` | Довідка та версія |

### Інтерактивний вибір

- Стрілки вгору/вниз для переміщення
- Введіть текст, щоб відфільтрувати хости
- Enter — підключитися, Esc — вийти

Вибір з'являється лише тоді, коли вхід є терміналом. Якщо вивід передається в конвеєр або вказано `-l`, виводиться лише таблиця.

### Таблиця

Стовпці: номер, хост, адреса (`HostName`), користувач, порт (22, якщо не вказано), ключ (`IdentityFile`, шлях скорочено до `~`).

- Хости з шаблонами (`Host *`, `?`, `!`) та блоки `Match` ігноруються.
- `Include` підтримується.
- Кольори вимикаються змінною `NO_COLOR` або коли вивід не є терміналом.
- Неонові кольори банера використовують 24-бітний колір: потрібен термінал, що його підтримує (наприклад, Windows Terminal).

## Збірка

Вимоги: [Rust](https://rustup.rs) (stable). У Windows також потрібні Visual Studio Build Tools із робочим навантаженням C++.

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Збірка та тести:

```
cargo test
cargo build --release
```

Виконуваний файл знаходиться в `target/release/sshl` (`sshl.exe` у Windows).

## Встановлення

Скопіюйте виконуваний файл до теки, що входить до `PATH`.

Windows (PowerShell):

```powershell
Copy-Item target\release\sshl.exe $env:USERPROFILE\.local\bin\sshl.exe -Force
```

Linux / macOS:

```
install -Dm755 target/release/sshl ~/.local/bin/sshl
```

У Windows копіювання не вдасться, якщо `sshl.exe` досі запущено (наприклад, залишився відкритий вибір): спершу закрийте його.

## Структура

- `src/main.rs`: аргументи, банер, таблиця, вибір і підключення
- `src/config.rs`: парсер `~/.ssh/config` (з модульними тестами)
