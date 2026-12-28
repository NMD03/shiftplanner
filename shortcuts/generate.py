#!/usr/bin/env python3
"""Creates the unsigned Shortcut files described in README.md. Sign them on a Mac.

Apple does not document the file format. Test every new version with the files in
"1-test" first: they show what would be deleted instead of deleting it.
"""
import plistlib
import shlex
from pathlib import Path
from uuid import uuid4

BUILD = Path(__file__).resolve().parent / "build"
REMINDER_LIST = "Shift alarms"
CALENDARS = {"apple": "Shifts", "google": "Shifts Google"}


def attachment(value):
    return {"Value": value, "WFSerializationType": "WFTextTokenAttachment"}


def variable(name):
    return {"Type": "Variable", "VariableName": name}


def text(value):
    """A text field that contains only this variable."""
    return {
        "Value": {"string": "\ufffc", "attachmentsByRange": {"{0, 1}": value}},
        "WFSerializationType": "WFTextTokenString",
    }


SHORTCUT_INPUT = {"Type": "ExtensionInput"}
REPEAT_ITEM = variable("Repeat Item")


class Shortcut:
    def __init__(self):
        self.actions = []
        self.questions = []

    def add(self, action, output=None, **parameters):
        """Appends an action and returns a reference to its output."""
        uuid = str(uuid4()).upper()
        self.actions.append({
            "WFWorkflowActionIdentifier": f"is.workflow.actions.{action}",
            "WFWorkflowActionParameters": {"UUID": uuid, **parameters},
        })
        return {"Type": "ActionOutput", "OutputName": output, "OutputUUID": uuid}

    def read_input(self):
        # Without input, for example when started by hand, everything would be deleted.
        group = str(uuid4()).upper()
        self.add("conditional", GroupingIdentifier=group, WFControlFlowMode=0,
                 WFCondition=101,  # does not have any value
                 WFInput={"Type": "Variable", "Variable": attachment(SHORTCUT_INPUT)})
        self.add("exit")
        self.add("conditional", GroupingIdentifier=group, WFControlFlowMode=2)
        return self.add("detect.dictionary", "Dictionary", WFInput=attachment(SHORTCUT_INPUT))

    def value(self, dictionary, key):
        return self.add("getvalueforkey", "Dictionary Value",
                        WFInput=attachment(dictionary), WFDictionaryKey=key)

    def date(self, dictionary, key):
        """Stores a date in a variable with the name of the key."""
        dates = self.add("detect.date", "Dates", WFInput=attachment(self.value(dictionary, key)))
        self.add("setvariable", WFVariableName=key, WFInput=attachment(dates))
        return variable(key)

    def find(self, kind, output, rows, bounded):
        return self.add(f"filter.{kind}", output, WFContentItemFilter={
            "Value": {
                "WFActionParameterFilterPrefix": 1,  # all rows must be true
                "WFActionParameterFilterTemplates": rows,
                "WFContentPredicateBoundedDate": bounded,
            },
            "WFSerializationType": "WFContentPredicateTableTemplate",
        })

    def ask_on_import(self, name, question):
        """Lets the user pick the calendar or list of the last action: its ID differs per device."""
        self.actions[-1]["WFWorkflowActionParameters"]["WFCalendarItemCalendar"] = name
        self.questions.append({
            "ActionIndex": len(self.actions) - 1,
            "Category": "Parameter",
            "ParameterKey": "WFCalendarDescriptor",
            "Text": question,
        })

    def show(self, value):
        self.add("showresult", Text=text(value))

    def save(self, path):
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("wb") as file:
            plistlib.dump({
                "WFWorkflowActions": self.actions,
                "WFWorkflowImportQuestions": self.questions,
                "WFWorkflowClientVersion": "1030.2",
                "WFWorkflowMinimumClientVersion": 900,
                "WFWorkflowMinimumClientVersionString": "900",
                "WFWorkflowHasShortcutInputVariables": True,
                "WFWorkflowIcon": {
                    "WFWorkflowIconGlyphNumber": 59768,
                    "WFWorkflowIconStartColor": 4251333119,
                },
                "WFWorkflowInputContentItemClasses": ["WFStringContentItem"],
                "WFWorkflowTypes": [],
            }, file, fmt=plistlib.FMT_BINARY)


def name_row(field, name):
    return {
        "Property": field, "Operator": 4, "Removable": True,
        "Values": {"Enumeration": {"Value": name, "WFSerializationType": "WFStringSubstitutableState"}},
    }


def calendar_shortcut(calendar, delete):
    shortcut = Shortcut()
    data = shortcut.read_input()
    start, end = shortcut.date(data, "from"), shortcut.date(data, "to")
    rows = [
        name_row("Calendar", calendar),
        {
            "Property": "Start Date", "Operator": 1003, "Removable": False, "Bounded": True,
            "Values": {"Date": attachment(start), "AnotherDate": attachment(end)},
        },
    ]

    events = shortcut.find("calendarevents", "Calendar Events", rows, True)
    if delete:
        shortcut.add("removeevents", WFInputEvents=attachment(events))
    else:
        shortcut.show(events)

    group = str(uuid4()).upper()
    shortcut.add("repeat.each", GroupingIdentifier=group, WFControlFlowMode=0,
                 WFInput=attachment(shortcut.value(data, "events")))
    event_start, event_end = shortcut.date(REPEAT_ITEM, "start"), shortcut.date(REPEAT_ITEM, "end")
    title = shortcut.value(REPEAT_ITEM, "title")
    shortcut.add("addnewevent", WFCalendarItemTitle=text(title),
                 WFCalendarItemStartDate=text(event_start), WFCalendarItemEndDate=text(event_end),
                 WFCalendarItemAllDay=False, WFAlertTime="None", ShowWhenRun=False)
    shortcut.ask_on_import(calendar, f"Choose the calendar “{calendar}”.")
    shortcut.add("repeat.each", GroupingIdentifier=group, WFControlFlowMode=2)

    found = shortcut.find("calendarevents", "Calendar Events", rows, True)
    shortcut.show(shortcut.add("count", "Count", WFCountType="Items", Input=attachment(found)))
    return shortcut


def alarm_shortcut(delete):
    shortcut = Shortcut()
    data = shortcut.read_input()
    rows = [name_row("List", REMINDER_LIST)]

    reminders = shortcut.find("reminders", "Reminders", rows, False)
    if delete:
        shortcut.add("removereminders", WFInputReminders=attachment(reminders))
    else:
        shortcut.show(reminders)

    group = str(uuid4()).upper()
    shortcut.add("repeat.each", GroupingIdentifier=group, WFControlFlowMode=0,
                 WFInput=attachment(shortcut.value(data, "alarms")))
    due = shortcut.date(REPEAT_ITEM, "due")
    title = shortcut.value(REPEAT_ITEM, "title")
    shortcut.add("addnewreminder", WFCalendarItemTitle=text(title), WFAlertEnabled="Alert",
                 WFAlertCondition="At Time", WFAlertCustomTime=text(due), WFUrgent=True)
    shortcut.ask_on_import(REMINDER_LIST, f"Choose the list “{REMINDER_LIST}”.")
    shortcut.add("repeat.each", GroupingIdentifier=group, WFControlFlowMode=2)

    found = shortcut.find("reminders", "Reminders", rows, False)
    shortcut.show(shortcut.add("count", "Count", WFCountType="Items", Input=attachment(found)))
    return shortcut


def main():
    print("Created. To sign the files, run these commands on the Mac:\n")
    for folder, delete in (("1-test", False), ("2-final", True)):
        # The file name becomes the name of the Shortcut, and the app starts it by that name.
        files = {
            f"{account}/Shiftplanner.shortcut": calendar_shortcut(calendar, delete)
            for account, calendar in CALENDARS.items()
        }
        files["alarms/Shiftplanner Alarms.shortcut"] = alarm_shortcut(delete)

        for name, shortcut in files.items():
            deletes = any(".remove" in a["WFWorkflowActionIdentifier"] for a in shortcut.actions)
            assert deletes == delete, "test files must never delete anything"
            unsigned, signed = BUILD / folder / name, BUILD / "signed" / folder / name
            shortcut.save(unsigned)
            signed.parent.mkdir(parents=True, exist_ok=True)
            print(f"shortcuts sign --mode anyone --input {shlex.quote(str(unsigned))} "
                  f"--output {shlex.quote(str(signed))}")


if __name__ == "__main__":
    main()
