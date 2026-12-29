# A bar on the left or right

**Why.** Today the bar sits at the bottom or the top. People want it upright at a side, as in Windows 10,
which leaves the height of the screen to the windows.

**Goals**
- `bar.edge` takes `Left` and `Right` too; the settings offer all four in every language. The default stays `Bottom`.
- Order as in Windows 10 with the taskbar at a side, from the top: Start, apps, widgets, pill, tray,
  status (weather, network, sound, battery, time, date) · show desktop in the bottom corner.
  Inside the widget group the order of the settings holds. Only the order is taken from Windows 10: the islands stand
  close together in the middle of the side, as they do on the lying bar, and are not spread to the ends.
- Slim: icons, rings and short numbers. Clicking opens the same full panels as before.
- Maximised windows, panels, menus, tips, auto-hide, the touch at the edge, magnifying and dragging apps follow the side.
- A notification, a login code or a screenshot makes the pill spread sideways into the screen for as long as it shows.
- Short of height, widgets go before apps.

**Not goals.** Rotated text, a different edge per monitor, upright panels.
**Must not happen.** Any change to how the bar looks or behaves at the bottom or top.

**Approaches**
- A. Compact icons and numbers (chosen): slim, at the price of less text.
- B. Text turned by 90°: everything stays, but is hard to read.
- C. A bar about 150 units wide: readable, but takes much of the screen.

**Left to the builder.** The compact form of each widget, and how the axis is passed through the code.
