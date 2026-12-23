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

## Реплеи

На вкладке «Реплеи» включается запись каждой игры и лежат записанные прохождения (папка `replays`).
На каждого персонажа один реплей: выход из игры его не обрывает, следующий запуск продолжает.
Файл хранит не видео, а то, из чего игра сама повторит каждый ход, около 2 МБ за 10 минут:

- при первом просмотре ходы загружаются (на 10 минут игры уходит около двух), загруженное видно на шкале и
  сохраняется в `cache\replays\states` (до 6 ГБ, старое удаляется само);
- внутри локации любой ход открывается сразу, другая локация - после короткой загрузки;
- кнопки -10, -1, +1, +10 ходов, прошлая и следующая локация, скорость от 0.5 до 16;
- на паузе игра ваша: инвентарь, лог, ходьба. «Вернуть ход» (F9) или воспроизведение отменяют сделанное;
- ваши сохранения реплей не читает и не меняет;
- реплею нужны те же игра, моды и движок. Когда они меняются, лаунчер хранит старые (около 190 МБ
  в `cache\replays`), пока жив хоть один их реплей.

---

# Rogue Shard Launcher (English)

A launcher for Stoneshard with the Rogue Shard mod. It patches the mods in its `mods` folder into
a `data.win` and runs the game on the Rogue Shard engine, without changing the game's folder.

Download `RogueShard_Launcher-<n>.zip` from [Releases](../../releases), unpack it anywhere and run
`Launcher.exe`. Settings has two switches, both on by default: the mod updates itself from the
newest `v<version>` release, and the launcher from the newest `launcher-<n>` release (version 1.<n>: `launcher-18` is 1.18, shown under the title).

## Replays

The Replays tab switches recording on and lists the recorded playthroughs (`replays`), one for each
character: leaving the game does not end it, the next start goes on with it. A file holds no video but
what the game needs to work every turn out again, about 2 MB for 10 minutes. The turns load the
first time a replay is watched (about two minutes for 10 of play) and are kept in `cache\replays\states`
(up to 6 GB). Any turn of a location opens at once, another location after a short load. While it is
paused the game is yours; "Restore turn" (F9) or playing on takes back what you did. Your saves are
neither read nor written. A replay needs its own build of the game, the mods and the engine: the
launcher keeps the old one (about 190 MB in `cache\replays`) while a replay needs it.

## Building

`cargo build --release` (Rust, Windows; WebView2 runtime). The engine (`rsr.exe`) and the mod
patcher (`patcher\`) ship in the release zip and are not part of this repository.
