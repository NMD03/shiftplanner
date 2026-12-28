// Run build.sh first, then: node --test crates/shift-wasm/test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import {
  alarm_times,
  calendar_file,
  compare_schedules,
  day_options,
  employee_labels,
  initSync,
  parse_schedule,
  schedule_from_codes,
  statistics,
} from './pkg/shift_wasm.js';

initSync({ module: readFileSync(new URL('./pkg/shift_wasm_bg.wasm', import.meta.url)) });

const fragment = (text, x, y) => ({ text, x, y, width: 4 });
const page = [
  fragment('Januar', 165, 548),
  fragment('Jahr 2027', 209, 548),
  ...Array.from({ length: 31 }, (_, i) => fragment(String(i + 1), 120 + 20 * i, 530)),
  fragment('Person A', 25, 513),
  fragment('F1', 120, 513),
  fragment('X', 140, 513),
  fragment('6', 120, 495),
];

test('lists employees', () => {
  assert.deepEqual(employee_labels(page), ['Person A']);
});

test('parses a schedule', () => {
  const schedule = parse_schedule(page, 'Person A');

  assert.equal(schedule.year, 2027);
  assert.equal(schedule.month, 1);
  assert.equal(schedule.days.length, 31);
  assert.deepEqual(schedule.days[0], {
    date: '2027-01-01',
    code: 'F1',
    assignment: { type: 'Work', start_minutes: 450, end_minutes: 810, paid_minutes: 360 },
  });
  assert.deepEqual(schedule.days[1].assignment, { type: 'DayOff' });
});

test('calculates alarm times', () => {
  const schedule = parse_schedule(page, 'Person A');
  const lead = { type: 'Parts', preparation_minutes: 45, commute_minutes: 30, buffer_minutes: 15 };
  const alarms = alarm_times(schedule, { lead, no_alarm_codes: [] });

  assert.equal(alarms.length, 31);
  assert.equal(alarms[0], '2027-01-01T06:00:00');
  assert.equal(alarms[1], undefined);

  const total = { type: 'Total', total_minutes: 100 };
  const first = (rules) => alarm_times(schedule, { lead: total, no_alarm_codes: [], ...rules })[0];
  assert.equal(first({}), '2027-01-01T05:50:00');
  assert.equal(first({ no_alarm_from_minutes: 450 }), undefined);
  assert.equal(first({ no_alarm_codes: ['F1'] }), undefined);
});

test('compares two versions', () => {
  const old = parse_schedule(page, 'Person A');
  const changed = page.map((f) => (f.text === 'F1' ? { ...f, text: 'F6' } : f));

  const changes = compare_schedules(old, parse_schedule(changed, 'Person A'));

  assert.equal(changes.length, 1);
  assert.equal(changes[0].kind, 'ShiftChanged');
  assert.equal(changes[0].old.code, 'F1');
  assert.equal(changes[0].new.code, 'F6');
  assert.deepEqual(compare_schedules(old, old), []);
});

test('creates a calendar file', () => {
  const file = calendar_file(parse_schedule(page, 'Person A'), Date.UTC(2027, 0, 1, 12));

  assert.match(file, /DTSTAMP:20270101T120000Z\r\nDTSTART:20270101T073000\r\n/);
});

test('calculates statistics', () => {
  assert.deepEqual(statistics([parse_schedule(page, 'Person A')]), {
    shifts: 1,
    paid_minutes: 360,
    weekend_shifts: 0,
    days_off: 1,
    vacation_days: 0,
    target_minutes: 0,
    actual_minutes: 0,
    months_with_target: 0,
    codes: [{ code: 'F1', paid_minutes: 360, count: 1 }],
  });
});

test('builds a month from edited codes', () => {
  const schedule = parse_schedule(page, 'Person A');
  const codes = schedule.days.map((day) => day.code);
  codes[1] = 'F2';

  const edited = schedule_from_codes(schedule.year, schedule.month, codes);

  assert.deepEqual(edited.days[0], schedule.days[0]);
  assert.equal(edited.days[1].assignment.paid_minutes, 480);
  assert.equal(day_options().length, 25);
  assert.ok(day_options().every(([, assignment]) => assignment));
});

test('throws readable errors', () => {
  const thrown = (run) => {
    try {
      run();
    } catch (error) {
      return error;
    }
    assert.fail('expected an error');
  };

  assert.deepEqual(thrown(() => employee_labels([])), { type: 'HeaderNotFound' });
  assert.deepEqual(thrown(() => parse_schedule(page, 'Nobody')), { type: 'EmployeeNotFound' });
  assert.deepEqual(thrown(() => parse_schedule([...page, fragment('F9', 160, 513)], 'Person A')), {
    type: 'Schedule',
    detail: { type: 'UnknownCode', date: '2027-01-03', code: 'F9' },
  });
});
