import type { MonthlySchedule } from './wasm';

const KEY = 'saved-months';

/** One person's month. Other people's rows from the PDF are never stored. */
export interface SavedMonth {
  label: string;
  schedule: MonthlySchedule;
}

/** Keyed by month, such as "2027-01". */
export type SavedMonths = Record<string, SavedMonth>;

export function monthKey(schedule: MonthlySchedule): string {
  return `${schedule.year}-${String(schedule.month).padStart(2, '0')}`;
}

export function loadMonths(): SavedMonths {
  return JSON.parse(localStorage.getItem(KEY) ?? '{}');
}

export function saveMonth(month: SavedMonth): SavedMonths {
  // Read again first, so that months saved in another tab are kept.
  const months = { ...loadMonths(), [monthKey(month.schedule)]: month };
  localStorage.setItem(KEY, JSON.stringify(months));
  return months;
}
