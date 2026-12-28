import init, {
  alarm_times,
  calendar_file,
  compare_schedules,
  day_options,
  employee_labels,
  parse_schedule,
  schedule_from_codes,
  statistics as calculate_statistics,
} from '../../../crates/shift-wasm/pkg/shift_wasm.js';

// These types mirror the Rust structs in shift-core.
export interface TextFragment {
  text: string;
  x: number;
  y: number;
  width: number;
}

export type DayAssignment =
  | { type: 'Work'; start_minutes: number; end_minutes: number; paid_minutes: number }
  | { type: 'DayOff' }
  | { type: 'Vacation' }
  | { type: 'Unassigned' };

export interface ScheduledShift {
  date: string;
  code: string;
  assignment: DayAssignment;
}

export interface MonthlySchedule {
  year: number;
  month: number;
  days: ScheduledShift[];
  /** Missing if the PDF shows no target, and in months saved before this existed. */
  hours?: { target_minutes: number; day_minutes: number[]; total_missing?: boolean };
}

export interface AlarmPreferences {
  lead: LeadTime;
  /** Shifts that start at this minute of the day or later get no alarm. */
  no_alarm_from_minutes?: number;
  no_alarm_codes: string[];
}

export type LeadTime =
  | {
      type: 'Parts';
      preparation_minutes: number;
      commute_minutes: number;
      buffer_minutes: number;
    }
  | { type: 'Total'; total_minutes: number };

export interface ScheduleChange {
  kind: 'ShiftAdded' | 'ShiftChanged' | 'ShiftRemoved' | 'EntryMissing' | 'NonWorkingDay';
  old: ScheduledShift;
  new: ScheduledShift;
}

export interface Statistics {
  shifts: number;
  paid_minutes: number;
  weekend_shifts: number;
  days_off: number;
  vacation_days: number;
  target_minutes: number;
  actual_minutes: number;
  months_with_target: number;
  codes: { code: string; paid_minutes: number; count: number }[];
}

type ScheduleError =
  | { type: 'InvalidMonth'; year: number; month: number }
  | { type: 'WrongDayCount'; expected: number; found: number }
  | { type: 'UnknownCode'; date: string; code: string };

type ParseError =
  | { type: 'HeaderNotFound' | 'MonthNotFound' | 'EmployeeNotFound' }
  | { type: 'Schedule'; detail: ScheduleError }
  | { type: 'HoursMismatch'; detail: { date: string; code: string; hours: string } };

let loading: Promise<unknown> | undefined;

/** Must finish before any function below that is not async is called. */
export async function loadWasm(): Promise<void> {
  await (loading ??= init());
}

export async function employeeLabels(fragments: TextFragment[]): Promise<string[]> {
  await loadWasm();
  return employee_labels(fragments);
}

export async function parseSchedule(
  fragments: TextFragment[],
  label: string,
): Promise<MonthlySchedule> {
  await loadWasm();
  return parse_schedule(fragments, label);
}

/** One entry per day, undefined for days without an alarm. */
export function alarmTimes(
  schedule: MonthlySchedule,
  preferences: AlarmPreferences,
): (string | undefined)[] {
  return alarm_times(schedule, preferences);
}

/** Both schedules must be for the same month. */
export function compareSchedules(old: MonthlySchedule, new_: MonthlySchedule): ScheduleChange[] {
  return compare_schedules(old, new_);
}

/** The content of an .ics file with one event per shift. */
export function calendarFile(schedule: MonthlySchedule): string {
  return calendar_file(schedule, Date.now());
}

/** Adds up one person's months. */
export function statistics(schedules: MonthlySchedule[]): Statistics {
  return calculate_statistics(schedules);
}

/** Every code a day can have, as pairs of code and assignment. */
export function dayOptions(): [string, DayAssignment][] {
  return day_options();
}

/** Returns the month with another code on one day. */
export function changeDay(schedule: MonthlySchedule, index: number, code: string): MonthlySchedule {
  const codes = schedule.days.map((day, i) => (i === index ? code : day.code));
  return { ...schedule_from_codes(schedule.year, schedule.month, codes), hours: schedule.hours };
}

/** Throws if the data, for example from a file, is not a valid month. */
export function checkSchedule(schedule: MonthlySchedule): MonthlySchedule {
  // Rust checks the types here, and the codes and number of days below.
  statistics([schedule]);
  const codes = schedule.days.map((day) => day.code);
  return { ...schedule_from_codes(schedule.year, schedule.month, codes), hours: schedule.hours };
}

export function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;

  const parseError = error as ParseError;
  switch (parseError.type) {
    case 'HeaderNotFound':
      return 'No line with the day numbers was found. Is this a schedule PDF?';
    case 'MonthNotFound':
      return 'The month or year was not found in the PDF.';
    case 'EmployeeNotFound':
      return 'This person was not found in the PDF.';
    case 'HoursMismatch': {
      const { date, code, hours } = parseError.detail;
      return `${date}: the code "${code}" does not fit the printed hours "${hours}".`;
    }
    case 'Schedule':
      return scheduleErrorMessage(parseError.detail);
  }
}

function scheduleErrorMessage(error: ScheduleError): string {
  switch (error.type) {
    case 'InvalidMonth':
      return `${error.month}/${error.year} is not a valid month.`;
    case 'WrongDayCount':
      return `The month has ${error.expected} days, but the PDF shows ${error.found}.`;
    case 'UnknownCode':
      return `${error.date}: unknown code "${error.code}".`;
  }
}
