import type { MonthlySchedule } from './wasm';

const KEY = 'saved-months';

export interface PersonMonth {
  label: string;
  schedule: MonthlySchedule;
}

/** The user's own month, and everyone's including theirs. Stays in this browser. */
export interface SavedMonth extends PersonMonth {
  /** Missing in months that were saved before team statistics existed. */
  team?: PersonMonth[];
  /** Days the user changed by hand, with the code from the PDF. */
  edited?: Record<string, string>;
}

/** Keyed by month, such as "2027-01". */
export type SavedMonths = Record<string, SavedMonth>;

export function monthKey(schedule: MonthlySchedule): string {
  return `${schedule.year}-${String(schedule.month).padStart(2, '0')}`;
}

export function loadMonths(): SavedMonths {
  return JSON.parse(localStorage.getItem(KEY) ?? '{}');
}

// These functions read again first, so that changes from another tab are kept.

export function saveMonth(month: SavedMonth): SavedMonths {
  return saveMonths({ [monthKey(month.schedule)]: month });
}

/** Replaces these months and keeps the others. */
export function saveMonths(changed: SavedMonths): SavedMonths {
  const months = { ...loadMonths(), ...changed };
  localStorage.setItem(KEY, JSON.stringify(months));
  // Asks the browser not to delete the data when storage runs low. It may refuse.
  navigator.storage?.persist?.().catch(() => {});
  return months;
}

export function deleteMonth(key: string): SavedMonths {
  const months = loadMonths();
  delete months[key];
  localStorage.setItem(KEY, JSON.stringify(months));
  return months;
}
