# Getting started

## Open Aha Flipbook

Choose **Open Aha Flipbook** in Aha Store. The editor opens in a new tab. You can start a new document or press **Escape** to explore the sample animation. Press **F5** to insert a frame and **Ctrl+Z** to undo the change.

Use **File › Save** to save a document through your browser. Browser recovery space is limited and clearing site data removes recovery copies and preferences. Save before reloading. Updates come through Aha Store, not through an installer in the editor.

### Running the AppImage

No AppImage or application-menu integration is needed for this web edition.

### Portable copies

This edition does not use a desktop profile or portable settings folder. To work on another computer, save your `.anicraft` file and open it in the editor there.

See [browser limits](troubleshooting-and-faq.md#the-web-version) for supported features.

## A note on keys

This guide writes shortcuts the Windows and Linux way. On macOS, Aha Flipbook uses ⌘ (Command)
wherever the guide says Ctrl, and ⌥ (Option) wherever it says Alt. So **Ctrl+S** is **⌘S**
on a Mac, and **Ctrl+Shift+S** is **⇧⌘S**. The menus always show the keys for your computer, and you can change any shortcut
(see [Preferences, shortcuts and accessibility](preferences-shortcuts-accessibility.md)).

## The start screen

When you open Aha Flipbook without a document, the start screen appears.

![The start screen, with new document sizes, templates, Open, the sample animation and recent files](images/start-screen.png)

From here you can:

* **Create new**: pick a size. HD video is 1280 × 720, Full HD video is 1920 × 1080, Square
  post is 1080 × 1080 and Vertical story is 1080 × 1920. Under **Custom size**, type a width
  and height, choose a frame rate and press **Create**.
* **Templates**: start from a ready-made document: Leaderboard banner (728 × 90), Rectangle
  banner (300 × 250), Social square (1080 × 1080 at 30 fps), Storyboard 16:9 (six labelled
  panels), Character turnaround and a Lip-sync mouth chart. Templates come with named layers,
  and with guides on a locked guide layer that show while you draw but never export.
  Creating your own reusable templates is a desktop-only feature.
* **Open…**: open an Aha Flipbook document, or an Animate `.fla` or `.xfl` file.
* **Sample animation**: open a short animation (a bouncing ball, a spinning star and a sun
  over hills, 48 frames at 24 fps) to look at and take apart.
* **Recent**: your last documents, each with a picture of its first frame. You can pin
  favourites to the top, and remove files from the list.

You can also drop a document anywhere on the window to open it.

Press **Esc** to close the start screen and go back to the document behind it. To get the
screen back later, choose **File › Start Screen**. If you'd rather not see it at every start,
clear **Show this screen when Aha Flipbook starts** at the bottom.

The same choices are in the File menu: **File › New** (**Ctrl+N**, **⌘N** on macOS),
**File › New from Template…**, **File › New from Sample**, **File › Open…** (**Ctrl+O**)
and **File › Open Recent**.

## The window at a glance

![The Aha Flipbook window with the sample animation: tools on the left, the stage in the middle, the timeline below and Properties and the Library on the right](images/workspace.png)

* The **Tools** panel is the column on the left.
* The **stage** in the middle is your canvas. What's inside the stage rectangle is what your
  movie shows.
* The **Timeline** below holds the layers and frames.
* **Properties**, **Align**, the **Library** and **History** are on the right.
* The **status bar** at the bottom tells you what the current tool does and what just
  happened.

The [Workspace](workspace.md) chapter explains each part.

## Draw your first shape

1. Make a new document: on the start screen, click **HD video**.
2. Pick the **Rectangle** tool in the Tools panel, or press **R**.
3. In **Properties**, under **Rectangle tool**, click the **Fill** swatch and choose a colour.
   The **Stroke** row sets the outline's colour and width. Its checkbox turns the outline off.
4. Drag on the stage. Hold **Shift** to draw a square.
5. Press **V** for the **Selection** tool, then click the shape to select it. Drag it to
   move it.

Try the **Oval** tool (**O**) as well, and the **Brush** (**B**) for painting by hand. The
[Drawing](drawing.md) chapter covers every tool.

## Make it move: your first tween

A tween fills in the frames between two poses for you. Here is the classic way, which works
as it does in Animate.

1. Select your shape with the Selection tool (**V**).
2. Choose **Modify › Convert to Symbol…** (**F8**). Give it a name, choose **Graphic** as
   the type, and press **OK**. The shape is now an instance of a symbol in the Library.
3. In the timeline, click frame 24 of the layer and press **F6** (**Insert › Timeline ›
   Keyframe**). The layer now runs from frame 1 to frame 24, with a keyframe at each end.
4. With the playhead on frame 24, drag the instance to a new place on the stage. You can
   also scale or rotate it with the **Free Transform** tool (**Q**).
5. Click any frame between 1 and 23, then choose **Insert › Create Classic Tween**. You can
   also use the **Create tween** menu in the timeline's header.
6. Press **Enter** to play it, and **Enter** again to stop.

To ease the motion in or out, click a frame inside the tween and pick an easing preset from
the timeline header. Motion tweens, shape tweens and easing curves are in
[Tweens](tweens.md).

## Save your work

Choose **File › Save** (**Ctrl+S**). The `.anicraft` document includes the images and sounds you imported. If your browser shows a save picker, choose the file to write. **Save** then writes to that same file in place. Use **File › Save As…** (**Ctrl+Shift+S**) to write to a different file and keep the earlier one.

If your browser cannot show a save picker, the document downloads instead. Check that the download finished: the editor can't tell, so it may still warn about unsaved work when you close.

Use **File › Open** to reopen a saved document. You can have several documents open in [document tabs](workspace.md#document-tabs). Save changes to each one before closing the browser tab.

## Autosave and crash recovery

By default, Aha Flipbook tries to save a recovery copy in this browser’s site storage every minute or after 25 changes, whichever comes first. The status bar shows the last successful copy. A confirmed save clears the document's recovery copy. Storage can fill up, and clearing site data removes recovery copies. Always keep your own file.

If the editor finds a copy after an interruption, **Recover unsaved work** offers three choices:

* **Restore** opens the copy as unsaved work. Save it to keep your own file.
* **Discard…** deletes the copy after confirmation.
* **Later** keeps it for **File › Recover Autosaved Documents…**.

To change how often autosave runs, or to turn it off, go to **Preferences › Files ›
Autosave**.

## Undo anything

Every change you make can be undone:

* **Edit › Undo** (**Ctrl+Z**) takes back the last step, and the menu item names it.
* **Edit › Redo** (**Ctrl+Y**) brings it back.
* The **History** panel, at the bottom of the right-hand dock, lists every step. Click one to
  go straight back to that point.

A whole drag counts as one step, however long it takes. Because undo is always there,
Aha Flipbook doesn't stop you with "are you sure?" questions for everyday edits. When something
big disappears, the status bar says how to undo it. Aha Flipbook only asks first when the loss
would be hard to recover, such as deleting a scene full of artwork or discarding autosaved
work.

## Export a GIF or a video

To export an **animated GIF**:

1. Choose **File › Export › Export Animated GIF…**.
2. Name the GIF and confirm the download. It contains the whole movie and loops.

**Video export is unavailable in the browser.** Installing a video encoder on your computer will not add it to this web editor.

For full-colour animation with real transparency, which GIF can't do, use **Export Animated
PNG…** or **Export Animated WebP…** in the same menu. To set up several formats at once and
write them all with one key, use **File › Publish Settings…** and **File › Publish**
(**Shift+F12**). See [Exporting and publishing](exporting-and-publish.md).

To watch your movie play with its buttons and scripts working, choose **Control › Test Movie**
(**Ctrl+Enter**).

## Where to go next

* [Workspace](workspace.md): panels, the command palette, zooming and panning, scenes.
* [Drawing](drawing.md): every tool, and how shapes merge.
* [Symbols and the Library](symbols-and-library.md): reusable artwork, movie clips and
  buttons.
* [Timeline](timeline.md) and [Tweens](tweens.md): layers, keyframes and animation.
* [Coming from Animate](coming-from-animate.md): what's the same, what's different and
  what isn't there yet.
* [Opening Animate files](opening-animate-files.md): bring your `.fla` and `.xfl` work
  across.
* [Troubleshooting and FAQ](troubleshooting-and-faq.md): when something doesn't go as
  expected.
