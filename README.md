# Shiftplanner

Reads a monthly shift schedule from a PDF, shows your shifts and wake-up times, and puts them into
the calendar and alarms of your iPhone.

**Open the app: https://nmd03.github.io/shiftplanner/**

- Import the PDF and choose your name
- Wake-up times from your own preparation time, with exceptions for late shifts
- Change shifts by hand, and see what changed when a new PDF arrives
- Calendar entries and alarms on the iPhone, or a calendar file for other devices
- Statistics for the whole team, with target and actual hours
- Backup to a file
- Works without internet after the first visit

> The app is made for **one specific PDF layout** and a fixed list of shift codes
> (`crates/shift-core/src/shift.rs`). Schedules from other workplaces will probably not work
> without changes.

## Your data

There is no server and no account. The PDF is read in your browser and not uploaded. Saved months,
including your colleagues' names and shifts, stay in the browser on that device. They are gone if you
clear the website data or delete the app from the home screen, and Safari can delete them if you do not
open the page for 7 days. So use the app from the home screen, and save a backup now and then. The backup file is not encrypted: do not share it.

What you add to the calendar or the alarms is stored there, and synced if you use iCloud or Google.

## Set it up on an iPhone

Alarms need **iOS 26.2 or newer**. Set everything up once:

### 1. Add the app to the home screen

Open https://nmd03.github.io/shiftplanner/ in Safari, tap **Share**, then **Add to Home Screen**. From
then on, always open the app there. It has its own data: if you already saved months in Safari, save a
backup there and load it in the app.

After the first start with internet, the app also opens without it.

### 2. Create a calendar and a list

Both must be **new and empty**, with exactly these names. The Shortcuts delete **everything** in the
list, and everything in the calendar for the month you add or remove.

| For | Create | Where |
|---|---|---|
| Shifts, with Apple | calendar `Shifts` | Calendar app, in iCloud |
| Shifts, with Google | calendar `Shifts Google` | calendar.google.com. The Google account must be set up on the iPhone |
| Alarms | list `Shift alarms` | Reminders app, in iCloud |

For the alarms, also check:

- **Settings > Apps > Reminders**: alarms are allowed.
- **Find My > Me**: this iPhone is used as your location. The alarms ring only there.

### 3. Install the Shortcuts

Open this page on the iPhone and download the test version first. It deletes nothing.
Choose **one** calendar version, as both have the same name.

| | Test version | Final version |
|---|---|---|
| Calendar, Apple | [download](https://github.com/NMD03/shiftplanner/raw/main/shortcuts/signed/1-test/apple/Shiftplanner.shortcut) | [download](https://github.com/NMD03/shiftplanner/raw/main/shortcuts/signed/2-final/apple/Shiftplanner.shortcut) |
| Calendar, Google | [download](https://github.com/NMD03/shiftplanner/raw/main/shortcuts/signed/1-test/google/Shiftplanner.shortcut) | [download](https://github.com/NMD03/shiftplanner/raw/main/shortcuts/signed/2-final/google/Shiftplanner.shortcut) |
| Alarms | [download](https://github.com/NMD03/shiftplanner/raw/main/shortcuts/signed/1-test/alarms/Shiftplanner%20Alarms.shortcut) | [download](https://github.com/NMD03/shiftplanner/raw/main/shortcuts/signed/2-final/alarms/Shiftplanner%20Alarms.shortcut) |

**After every import, open the Shortcut and check the calendar.** It can be set to the wrong one:

- `Shiftplanner`: **Add New Event** and both **Find Calendar Events** use your new calendar.
- `Shiftplanner Alarms`: **Add New Reminder** and both **Find Reminders** use `Shift alarms`, and
  **Urgent** is on.

Do not rename the Shortcuts, because the app starts them by name.

### 4. Test, then switch to the final version

1. Open the app, import a PDF with **future** shifts, save the month and enter your alarm times.
2. Tap **Add to calendar** and **Set alarms** twice each. The second time, the first message must list
   **only your shifts**. If it lists anything else, stop and do not install the final version.
3. Delete the test Shortcuts, install the final ones and check their calendar and list again.
4. Tap both buttons again. The duplicates disappear, and the number at the end matches the number of
   shifts or alarms.
5. Set one reminder to a few minutes from now, turn on silent mode and lock the iPhone. It must ring.

Keep your normal alarm on until this has worked for several days.

## Every month

1. Import the new PDF and save it.
2. Tap **Add to calendar** and **Set alarms**.

Do the same after changing a shift or your alarm times. The iPhone does not update by itself.

## Development

You need Rust with the target `wasm32-unknown-unknown`, `wasm-bindgen-cli` in the version from
`Cargo.lock`, and Node.js 22.

```sh
cd frontend
npm ci
npm run wasm   # builds the Rust code, again after every change to it
npm run dev
```

Tests, from the main folder:

```sh
cargo test
node --test crates/shift-wasm/test.mjs   # after npm run wasm
```

| Folder | Content |
|---|---|
| `crates/shift-core` | Rust: PDF parser, alarms, comparison, statistics, calendar file |
| `crates/shift-wasm` | Makes the Rust code available in the browser |
| `frontend` | The page, with Vue and TypeScript |
| `shortcuts` | Creates the Shortcuts, see [its README](shortcuts/README.md) |

Every push to `main` is tested and published on GitHub Pages.
