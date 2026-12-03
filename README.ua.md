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
| `sshl -w`, `sshl --web` | Відкриває веб-інтерфейс (власне вікно) замість CLI |
| `sshl -h`, `sshl -V` | Довідка та версія |

### Веб-інтерфейс

`sshl -w` відкриває вікно (фронтенд на Vue у системному webview: WebView2 у Windows, WebKitGTK у Linux, WKWebView у macOS) з тією самою таблицею хостів, а також фільтром, сортуванням і кнопкою **Відкрити термінал**, яка запускає `ssh <alias>` у вашому терміналі. `-w` не можна поєднувати з `-l`, `--raw` чи alias; `-c <file>` працює.

У Linux потрібна бібліотека WebKitGTK (наприклад, `libwebkit2gtk-4.1` у Debian/Ubuntu).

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

Вимоги: [Rust](https://rustup.rs) (stable) і [Node.js](https://nodejs.org) 20+ (лише для збірки веб-фронтенду). У Windows також потрібні Visual Studio Build Tools із робочим навантаженням C++. У Linux встановіть `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` і `libxdo-dev`.

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Спершу зберіть фронтенд (він вбудовується у виконуваний файл), потім збірка та тести:

```
cd web && npm ci && npm run build && cd ..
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
- `src/web.rs`: власне вікно та API для фронтенду
- `src/terminal.rs`: відкриває термінал із `ssh <alias>` (залежно від ОС)
- `web/`: фронтенд на Vue 3 + Vite (результат у `web/dist`, вбудовується під час компіляції)
