import type { MonthlySchedule } from './wasm';

/** Shortcuts only exists on Apple devices. iPads call themselves "Macintosh". */
export const hasShortcuts = /iPhone|iPad|Macintosh/.test(navigator.userAgent);

/**
 * A link that starts the Shortcut described in shortcuts/README.md.
 * The Shortcut always empties the month first, so adding twice creates no duplicates
 * and removing is the same call without events.
 */
export function shortcutLink(schedule: MonthlySchedule, action: 'add' | 'remove'): string {
  const events = schedule.days.flatMap(({ date, code, assignment }) =>
    action === 'add' && assignment.type === 'Work'
      ? [
          {
            title: `Shift ${code}`,
            start: dateTime(date, assignment.start_minutes),
            end: dateTime(date, assignment.end_minutes),
          },
        ]
      : [],
  );
  const input = {
    from: dateTime(schedule.days[0].date, 0),
    to: dateTime(schedule.days[schedule.days.length - 1].date, 23 * 60 + 59),
    events,
  };

  return `shortcuts://run-shortcut?name=Shiftplanner&input=text&text=${encodeURIComponent(JSON.stringify(input))}`;
}

function dateTime(date: string, minutes: number): string {
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${date}T${pad(Math.floor(minutes / 60))}:${pad(minutes % 60)}:00`;
}
