# Rogue Shard Launcher

Лаунчер для [Stoneshard](https://store.steampowered.com/app/625960/Stoneshard/) с модом
[Rogue Shard](https://drake1ch.github.io/rogueshard-wiki/): собирает моды из своей папки `mods`
в `data.win` и запускает игру на движке Rogue Shard. Папку игры он не меняет.

## Установка

1. Stoneshard должна быть установлена (Steam). Если лаунчер не нашёл игру, укажите её папку:
   «Игра», «Указать папку».
2. Скачайте `RogueShard_Launcher-<n>.zip` из [Releases](../../releases) и распакуйте в любую папку.
3. Запустите `Launcher.exe` и нажмите «Играть».

Сохранения и настройки общие с обычной игрой. Steam засчитывает время игры.

## Обновления

В настройках лаунчера есть два переключателя, оба включены по умолчанию:

- **Обновлять мод автоматически**: при запуске лаунчер скачивает новый `RogueShard.sml` из
  последнего релиза `v<версия>` этого репозитория.
- **Обновлять лаунчер автоматически**: новый лаунчер (релиз `launcher-<n>`, версия 1.<n>: `launcher-18` это 1.18) ставится поверх
  старого, его версия видна под названием в окне лаунчера. Папка `mods`, настройки и сборка остаются.

## Демки

На вкладке «Демки» включается запись каждой игры и лежит список записанных (папка `demos`).
Демка хранит нажатия, а не видео, около 2 МБ за час, и проигрывает её сама игра:

- мотать можно в обе стороны по шкале или кнопками -100, -15, +15, +100 кадров, скорость от 0.5 до 16;
- «Поиграть» (F9) отдаёт игру вам с этого места: инвентарь, лог, ходьба. «К демке» возвращает всё как было;
- ваши сохранения демка не читает и не меняет;
- нужна та же сборка игры и модов. Когда моды меняются, лаунчер хранит старую сборку (около 190 МБ
  в `cache\demos`), пока жива хоть одна её демка.

---

# Rogue Shard Launcher (English)

A launcher for Stoneshard with the Rogue Shard mod. It patches the mods in its `mods` folder into
a `data.win` and runs the game on the Rogue Shard engine, without changing the game's folder.

Download `RogueShard_Launcher-<n>.zip` from [Releases](../../releases), unpack it anywhere and run
`Launcher.exe`. Settings has two switches, both on by default: the mod updates itself from the
newest `v<version>` release, and the launcher from the newest `launcher-<n>` release (version 1.<n>: `launcher-18` is 1.18, shown under the title).

## Demos

The Demos tab switches recording on and lists the recorded games (`demos`). A demo holds input, not
video (about 2 MB an hour), and the game itself plays it: go to any place, change the speed, or
take over from any frame (F9) and go back to the demo. Your saves are neither read nor written.
A demo needs its own build of the game and mods: after a mod update the launcher keeps the old one
(about 190 MB in `cache\demos`) while a demo needs it.

## Building

`cargo build --release` (Rust, Windows; WebView2 runtime). The engine (`rsr.exe`) and the mod
patcher (`patcher\`) ship in the release zip and are not part of this repository.
