# Snow Desk

После клонирования сначала соберите нужную версию по инструкции ниже. Каталог dist и скомпилированный модуль WebAssembly исключены из Git.

## Fedora, GNOME Shell 50, Wayland

Запустите из каталога проекта `./install-linux.sh`. Установка действует для текущего пользователя.
Если GNOME ещё не обнаружил расширение, выйдите из сеанса и войдите снова,
затем выполните `gnome-extensions enable snow-desk@local`.
Кнопка ❄ на верхней панели открывает настройки. При переходе в обзор
или полноэкранный режим на любом мониторе таймер движения останавливается.
Параметры сохраняются в ~/.config/snow-desk.json.
Отключение через `gnome-extensions disable snow-desk@local`,
удаление через `gnome-extensions uninstall snow-desk@local`.
Для KDE, Cinnamon и других оболочек этот пакет не подходит.

## Windows 11 x64

Запустите dist/snow-desk.exe. Кнопка Snow вверху справа на рабочем столе
и значок в области уведомлений открывают меню. Pause приостанавливает снег,
Resume возобновляет, Exit закрывает программу. Настройки записываются
в HKCU\Software\SnowDesk. Автозапуск не добавляется.
Используется основной монитор. После смены разрешения перезапустите программу.
Пауза срабатывает, когда активное окно закрывает весь монитор, включая панель задач.
Это эвристика, которая может сработать и при скрытой панели задач.
Программа не подписана.

## Сборка

Общий код на Rust в src/lib.rs. GNOME загружает его как WebAssembly из GJS.
Для тестирования выполните cargo test --lib. Для пересборки с установленными целями Rust:

```sh
rustup target add wasm32-unknown-unknown x86_64-pc-windows-msvc
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/flakes.wasm linux/
mkdir -p dist
gnome-extensions pack --force --extra-source=fullscreen.js --extra-source=flakes.wasm --out-dir=dist linux
cargo rustc --manifest-path windows/Cargo.toml --release --target x86_64-pc-windows-msvc -- -C linker=rust-lld -C link-arg=/entry:start -C link-arg=/nodefaultlib
cp windows/target/x86_64-pc-windows-msvc/release/snow-desk.exe dist/
```

При отсутствии реализаций memcpy, memset и memcmp в стандартной поставке цели
используйте nightly с rust-src и добавьте к cargo +nightly rustc параметры
`-Zbuild-std=core -Zbuild-std-features=compiler-builtins-mem` перед разделителем --.

## Полноэкранный режим в GNOME

На текущем рабочем столе учитываются сигнал Mutter, полноэкранный флаг окна
и покрытие целого монитора безрамочным окном. Повторная проверка раз в 500 мс
обрабатывает смену размера без сигнала. Обычное развёрнутое окно с видимой
верхней панелью само по себе паузу не включает.

## GitHub Releases

В pull request для main запускаются тесты и сборки без публикации.
Чтобы выпустить версию, отправьте тег вида v0.1.0 на коммит с workflow.
GitHub Actions публикует EXE, ZIP расширения и SHA256SUMS после успешной сборки.
Для установки из релиза скачайте ZIP и выполните
`gnome-extensions install --force snow-desk@local.shell-extension.zip`,
затем перезайдите в сеанс и выполните `gnome-extensions enable snow-desk@local`.
