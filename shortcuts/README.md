# Calendar Shortcut

The buttons "Add to calendar" and "Remove from calendar" start a Shortcut named
`Shiftplanner`. It has to be created once by hand. Action names can differ
slightly between iOS versions.

> **Use a separate calendar.** The Shortcut deletes **every** event of the month in
> that calendar, not only shifts.

## Setup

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

## First test

Before adding **Remove Events** (6), put **Show Result** (`Calendar Events`) in its
place and run it once from the page. It must list only events from the `Shifts` calendar in
that month. Then replace it with **Remove Events**.

## Input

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
