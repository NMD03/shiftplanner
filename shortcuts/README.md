# Shortcuts

The app uses two Shortcuts. Generate them with a Mac, or create each once by hand:

- `Shiftplanner` adds and removes calendar events.
- `Shiftplanner Alarms` sets the alarms, see [below](#alarm-shortcut).

To only install them, follow the [main README](../README.md#set-it-up-on-an-iphone).

## Generate them with a Mac

`generate.py` creates the files, and a Mac signs them. iPhones only import signed files.
Apple does not document the format, so do not skip the test files.

1. Create the calendar and the list, **new and empty**, with exactly these names. The
   Shortcuts delete everything in them (calendar: of the month):
   - Apple: calendar `Shifts` in iCloud
   - Google: calendar `Shifts Google`, created on calendar.google.com and visible in the
     iPhone's Calendar app
   - Alarms: iCloud list `Shift alarms` in Reminders, see also
     [Before you start](#before-you-start)
2. On the Mac, run `python3 shortcuts/generate.py`, then the `shortcuts sign` commands it prints.
3. Send the files from `shortcuts/build/signed/1-test` to the iPhone, for example with AirDrop.
   Take **either** `apple` **or** `google`, as both are named `Shiftplanner`, and `alarms`.
   Files from outside of `signed` are refused as unsigned.
4. Open them on the iPhone. When asked, choose the calendar or list from step 1. Then open each
   Shortcut and check that **Add New Event** and **Add New Reminder** really use it: the wrong
   calendar can be set after the import. Shifts would then end up there, and never be removed.
5. Start them from the app **twice**. The test files delete nothing: they show what they found,
   then add the entries, then show how many there are. The second time, the first message
   must list **only** shifts. If it lists anything else, stop and do not use the final files.
6. Delete the test Shortcuts, import the files from `2-final` and start them from the app again.
   The number at the end must match the number of shifts or alarms.

The app starts the Shortcuts by name, so do not rename them.

To publish new versions for the main README, copy `build/signed` to `shortcuts/signed`.

## Calendar Shortcut

The buttons "Add to calendar" and "Remove from calendar" start a Shortcut named
`Shiftplanner`. This is how to create it by hand. Action names can differ
slightly between iOS versions.

> **Use a separate calendar.** The Shortcut deletes **every** event of the month in
> that calendar, not only shifts.

### Setup

1. In the Calendar app, create a new, empty calendar named `Shifts`.
   It can belong to iCloud or to a Google account that is set up on the iPhone.
2. In the Shortcuts app, create a Shortcut named exactly `Shiftplanner` with these actions:

   1. **If** `Shortcut Input` *does not have any value*: **Stop This Shortcut**. **End If**.
      Without this, starting the Shortcut by hand would search without dates.
   2. **Get Dictionary from Input** (`Shortcut Input`)
   3. **Get Value for** `from` in `Dictionary`, then **Get Dates from Input**,
      then **Set Variable** `From`
   4. **Get Value for** `to` in `Dictionary`, then **Get Dates from Input**,
      then **Set Variable** `To`
   5. **Find Calendar Events** where *all* are true:
      - *Calendar* is `Shifts`
      - *Start Date* is between `From` and `To`

      Leave *Limit* off.
   6. **Remove Events** (`Calendar Events`)
   7. **Get Value for** `events` in `Dictionary`
   8. **Repeat with Each** item in `Dictionary Value`:
      - **Get Value for** `start` in `Repeat Item`, then **Get Dates from Input**,
        then **Set Variable** `Start`
      - **Get Value for** `end` in `Repeat Item`, then **Get Dates from Input**,
        then **Set Variable** `End`
      - **Get Value for** `title` in `Repeat Item`
      - **Add New Event**: title `Dictionary Value`, from `Start` to `End`, calendar `Shifts`

### First test

Before adding **Remove Events** (6), put **Show Result** (`Calendar Events`) in its
place and run it once from the page. It must list only events from the `Shifts` calendar in
that month. Then replace it with **Remove Events**.

### Input

```json
{
  "from": "2027-01-01T00:00:00",
  "to": "2027-01-31T23:59:00",
  "events": [
    { "title": "Shift F1", "start": "2027-01-04T07:30:00", "end": "2027-01-04T13:30:00" }
  ]
}
```

"Remove from calendar" sends the same input with an empty `events` list.

## Alarm Shortcut

The buttons "Set alarms" and "Remove all alarms" start a Shortcut named
`Shiftplanner Alarms`. It creates one **urgent** reminder per alarm. Those ring like an
alarm, also in silent mode and during a Focus. This needs iOS 26.2 or newer.

> **Use a separate list.** The Shortcut deletes **every** reminder in that list.

### Before you start

- iCloud is turned on for Reminders.
- **Settings > Apps > Reminders**: alarms are allowed.
- **Find My > Me**: this iPhone is used as your location. Urgent reminders ring only there.

### Setup

1. In the Reminders app, create a new, empty iCloud list named `Shift alarms`.
2. In the Shortcuts app, create a Shortcut named exactly `Shiftplanner Alarms` with these actions:

   1. **If** `Shortcut Input` *does not have any value*: **Stop This Shortcut**. **End If**.
      Without this, starting the Shortcut by hand would delete all alarms.
   2. **Get Dictionary from Input** (`Shortcut Input`)
   3. **Find Reminders** where *List* is `Shift alarms`. Leave *Limit* off.
   4. **Remove Reminders** (`Reminders`)
   5. **Get Value for** `alarms` in `Dictionary`
   6. **Repeat with Each** item in `Dictionary Value`:
      - **Get Value for** `due` in `Repeat Item`, then **Get Dates from Input**,
        then **Set Variable** `Due`
      - **Get Value for** `title` in `Repeat Item`
      - **Add New Reminder**: `Dictionary Value` to the list `Shift alarms`,
        alert at `Due`, **Urgent** on
   7. **Find Reminders** where *List* is `Shift alarms`, then **Count** items,
      then **Show Result** `Count`

The last step matters: the app cannot see whether the Shortcut succeeded. The number has
to match the one on the button.

### First test

1. Before adding **Remove Reminders** (4), put **Show Result** (`Reminders`) in its place and
   run it from the page. It must list only reminders from `Shift alarms`.
2. Then replace it with **Remove Reminders** and run it again. iOS may ask you to allow
   deleting. Check that the number at the end is right.
3. Open one of the reminders: date, time and **Urgent** have to be correct.
4. For a test ring, change the time of one reminder to a few minutes from now, turn on silent
   mode and lock the iPhone. Afterwards, set the alarms from the page again.

### Input

```json
{ "alarms": [{ "title": "Shift F1", "due": "2027-01-04T06:00:00" }] }
```

"Remove all alarms" sends an empty `alarms` list.
