# Changes

## v0.2.4

Changed:
- `.ds-truncate` ends a long line in an ellipsis instead of fading it out; right-to-left lines
  still fade.

Fixed:
- A box's client rectangle no longer moves with the box's own scrolling (the renderer, ccac4ef5).

## v0.2.3

Fixed:
- Resizing the window with a menu open no longer panics when the menu stays where it was.
- A scroller whose pane is away (`SplitView { only }`) is where it was when the pane is drawn again.
- A `VirtualList` drawn with its cursor in view is not scrolled to put the cursor at the top.

## v0.2.2

Added:
- `MenuImage::Mark(String)`: a short text mark in a menu item's image slot, not part of its name.
- `VirtualList { onpage }`: Page Up and Page Down for an owner that moves the cursor itself.
- `AnchorRole` and `Popover { anchor_role }`: an anchor that is only a place takes no keyboard back.
- `data-focus-home` (host, `ui-blitz`): the element that takes the keyboard where only the window's
  root would be left.
- `ui-harness` reports a resized window (`WindowResized`), as a real window does.

Changed:
- A press that closes a menu, popover, sheet or opened sidebar reaches nothing under it.
- Return and Space with Ctrl, Alt or Super held are left to the app, by buttons and menus.
- A menu with the keyboard keeps Tab. An open submenu closes when the window changes size.
- A tooltip goes when its control moves or goes away, and none opens for a control that comes
  under a resting pointer.
- A row's question is whole, and its buttons stand under it in a narrow column; a segmented
  control too wide for its line wraps a label.
- Row details, section header actions and form footers are in the secondary ink.

Fixed:
- A press outside a popover no longer leaves the keyboard nowhere: once the popover has gone, the
  keyboard goes back to what had it.
- A sheet or alert arriving as a page closes focuses its default button, and no ring is drawn
  round a sheet or an opened sidebar.
- Escape after Tab in a sheet gives the keyboard back to what opened it.
- `VirtualList` keeps its place while its pane is away, follows a cursor sent to the end of a list
  that has just grown, and stays on the next row when every row in view is removed; its ring has
  all four edges.
- A search card's long rows fade at their end.
