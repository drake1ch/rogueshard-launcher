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
- **Обновлять лаунчер автоматически**: новый лаунчер (релиз `launcher-<n>`, версия 1.<n>: `launcher-20` это 1.20) ставится поверх
  старого, его версия видна под названием в окне лаунчера. Папка `mods`, настройки и сборка остаются.

## Реплеи

На вкладке «Реплеи» включается запись каждой игры и лежат записанные прохождения (папка `replays`).
На каждого персонажа один реплей: выход из игры его не обрывает, следующий запуск продолжает.
Файл хранит не видео, а запись ввода и состояние каждого хода, всё остальное берётся из игры на том
компьютере, где его смотрят. Это около 6 МБ за 10 минут:

- реплей открывается сразу целиком, до любого хода можно перемотать без ожидания. Всё нужное лежит в самом
  файле: чтобы поделиться прохождением, достаточно передать его. При первом просмотре на новой сборке
  игра несколько секунд готовит свои данные;
- сверху скорость и весь реплей с названиями городов, точек интереса и подземелий, под ним шкала ходов:
  колесо мыши меняет масштаб, голубая линия отмечает границу локации;
- кнопки -10, -1, +1, +10 ходов, прошлая и следующая локация, скорость от 0.5 до 16;
- на паузе можно смотреть инвентарь, персонажа, умения, журнал и лог. Действовать в мире нельзя;
- звук слышен на любой скорости и на паузе, во время перемотки он выключен;
- карандаш в списке даёт реплею своё название вместо имени персонажа (пустое возвращает имя);
- ваши сохранения реплей не читает и не меняет;
- смотреть лучше на той же версии Rogue Shard. Остальные моды могут быть другими: список записан в
  реплее, но не сверяется, а просмотр тогда может в чём-то разойтись с записью;
- реплеи, записанные до этой версии, открываются по-старому: ходы готовятся при просмотре, для них лаунчер
  хранит прежние сборку и движок (около 190 МБ в `cache\replays`).

---

# Rogue Shard Launcher (English)

A launcher for Stoneshard with the Rogue Shard mod. It patches the mods in its `mods` folder into
a `data.win` and runs the game on the Rogue Shard engine, without changing the game's folder.

Download `RogueShard_Launcher-<n>.zip` from [Releases](../../releases), unpack it anywhere and run
`Launcher.exe`. Settings has two switches, both on by default: the mod updates itself from the
newest `v<version>` release, and the launcher from the newest `launcher-<n>` release (version 1.<n>: `launcher-20` is 1.20, shown under the title).

## Replays

The Replays tab switches recording on and lists the recorded playthroughs (`replays`), one for each
character: leaving the game does not end it, the next start goes on with it. A file holds no video but
the input and the state of every turn, and takes all the rest from the game of whoever watches it, about
6 MB for 10 minutes. A replay opens at once as a whole and any turn can be gone to without waiting.
Everything is in the file, so handing it over is enough to share a playthrough. The first time on a new
build the game prepares its own data for a few seconds. While it is
paused the inventory, character, skills, journal and log can be looked at, but nothing can be done in
the world. Sound is heard at any speed and on pause, and is off while you seek. The pencil in the list
gives a replay a name of its own instead of the character's. Your saves are neither read nor written. It is
best watched with the same version of Rogue Shard. The other mods may differ (their list is noted in the
replay but not compared), and then it may not go quite as recorded. Replays recorded before this version
open as they did: their turns are worked out while you watch, and the launcher keeps the old build and
engine for them (about 190 MB in `cache\replays`).

## Building

`cargo build --release` (Rust, Windows; WebView2 runtime). The engine (`rsr.exe`) and the mod
patcher (`patcher\`) ship in the release zip and are not part of this repository.
