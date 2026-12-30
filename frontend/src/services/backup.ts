import { saveFile } from './files';
import { alarmForm, alarmPreferences, MAX_MINUTES, type AlarmForm } from './preferences';
import { loadMonths, monthKey, type PersonMonth, type SavedMonth, type SavedMonths } from './storage';
import { checkSchedule } from './wasm';

export interface Backup {
  app: 'shiftplanner';
  version: 1;
  /** Such as "2026-12-28T20:15:00.000Z". */
  created: string;
  months: SavedMonths;
  /** Missing if the alarm times were not set up. */
  alarm?: AlarmForm;
}

export async function saveBackup(): Promise<void> {
  const created = new Date();
  const backup: Backup = {
    app: 'shiftplanner',
    version: 1,
    created: created.toISOString(),
    months: loadMonths(),
    alarm: alarmPreferences.value ? alarmForm : undefined,
  };
  const name = `shiftplanner-backup-${created.toISOString().slice(0, 10)}.json`;
  const file = new File([JSON.stringify(backup)], name, { type: 'application/json' });

  await saveFile(file);
}

/** Throws if anything in the file is not valid, so that a damaged file changes nothing. */
export function readBackup(text: string): Backup {
  let backup: Backup;
  try {
    backup = JSON.parse(text);
  } catch {
    throw new Error('This file is not a backup, or it is damaged.');
  }
  if (backup?.app !== 'shiftplanner') throw new Error('This file is not a Shiftplanner backup.');
  if (backup.version !== 1) throw new Error('This backup was made by a different version of the app.');

  try {
    const months = Object.values(backup.months).map(checkMonth);
    return {
      app: backup.app,
      version: backup.version,
      created: new Date(backup.created).toISOString(),
      months: Object.fromEntries(months.map((month) => [monthKey(month.schedule), month])),
      alarm: backup.alarm && checkAlarm(backup.alarm),
    };
  } catch (e) {
    console.error(e);
    throw new Error('This backup is damaged. Nothing was changed.');
  }
}

function checkMonth(month: SavedMonth): SavedMonth {
  const { edited } = month;
  if (edited) Object.values(edited).forEach(checkText);
  return { ...checkPerson(month), team: month.team?.map(checkPerson), edited };
}

function checkPerson({ label, schedule }: PersonMonth): PersonMonth {
  return { label: checkText(label), schedule: checkSchedule(schedule) };
}

function checkAlarm(form: AlarmForm): AlarmForm {
  const minutes = (value: number | '') => {
    if (value !== '' && !(Number.isInteger(value) && value >= 0 && value <= MAX_MINUTES)) {
      throw new Error('invalid minutes');
    }
    return value;
  };
  if (!/^(([01]\d|2[0-3]):[0-5]\d)?$/.test(form.no_alarm_from)) throw new Error('invalid time');

  return {
    mode: form.mode === 'total' ? 'total' : 'parts',
    preparation_minutes: minutes(form.preparation_minutes),
    commute_minutes: minutes(form.commute_minutes),
    buffer_minutes: minutes(form.buffer_minutes),
    total_minutes: minutes(form.total_minutes),
    no_alarm_from: form.no_alarm_from,
    no_alarm_codes: form.no_alarm_codes.map(checkText),
  };
}

function checkText(value: string): string {
  if (typeof value !== 'string') throw new Error('invalid text');
  return value;
}
