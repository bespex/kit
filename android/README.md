# android: wide windows in Compose

The rules of [`../docs/bedienkonzept/BREITE-FENSTER.md`](../docs/bedienkonzept/BREITE-FENSTER.md) as Compose code, for the
Android apps (Maillet first, Tasqlet and Daylet next). Only androidx Compose (foundation, ui, animation); no colours, strings
or symbols of an app.

| File | What |
|---|---|
| `src/Wide.kt` | the threshold (`isWideWindow`, `LocalWide`), the widths (`TWO_COLUMNS`, `READ_WIDTH`, `FORM_WIDTH`, `SHEET_WIDTH`, …), `sideInsets`, `readWidth`, `formWidth`, `SideBySide`, `TwoColumnList`, `LocalInRail` |
| `src/Rails.kt` | `MainRail` (the bottom bar at the left), `RailTab`, `SubRail` and `SubFrame` (sub views), `RailDivider`, `RailColors` |

## Use it in an app

```sh
android/sync.sh <app>/android/app/src/main/java run.bespex.<app>.kit          # copy
android/sync.sh --check <app>/android/app/src/main/java run.bespex.<app>.kit  # are the copies current?
```

The copies carry a header "Do not edit". At the root of the app:

```kotlin
val wide = isWideWindow()
CompositionLocalProvider(LocalWide provides wide, LocalRailColors provides RailColors(page, line, ink, muted, accent)) {
    Box(Modifier.fillMaxSize().sideInsets(wide)) { if (wide) Row { MainRail(…); content } else Column { content; BottomBar(…) } }
}
```

The app gives its mark (logo with the magnifier, the angle back), its symbols and its press feedback; the kit gives place,
order and spacing. Which view uses two columns or a column on the right stays the app's decision (rule 3).

## Change it

Change `src/`, raise `VERSION` (a change that breaks a call needs a new major version), run `sync.sh` in every app that uses
it and build them. The code is checked by building the apps; the kit has no Gradle build of its own.
