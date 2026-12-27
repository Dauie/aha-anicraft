# Troubleshooting and FAQ

When something doesn't work the way you expect, start here. The first half covers practical
problems and their fixes; the second half answers the questions people ask most.

On macOS, press ⌘ where this guide says Ctrl, and ⌥ where it says Alt.

## The window won't open, or stays blank

Aha Flipbook needs WebGL to display the editor. If the startup message mentions WebGL, try a browser that supports it. If the editor never opened, reload the page using the browser’s reload button.

There is no desktop startup log to attach. If the problem continues, note the message on the page and follow [Reporting a bug](#reporting-a-bug).

## The stage is slow, flickers or looks wrong

The web editor draws the stage on the CPU and displays the editor through WebGL. Large scenes can take longer to redraw. Save a copy before troubleshooting. Check whether the problem also occurs in a small, new document and include that detail when [reporting a bug](#reporting-a-bug).

## The graphics card stopped in the middle of my work

If the editor still responds, save your work and check the saved file before reloading. A graphics failure does not guarantee a recovery copy. If the tab stopped responding, see [Aha Flipbook closed unexpectedly](#aha-flipbook-closed-unexpectedly).

## Fonts look different or are missing

The browser edition uses built-in fonts for the interface and for text in your animation. Installing a font on your computer does not add it to the editor.

Saved letter shapes can still display when a font is unavailable. Editing the text can change the layout. When importing an Animate file, check the report for substitutions and review the text before saving. See [Fonts](opening-animate-files.md#fonts).

## No sound on Linux

Aha Flipbook plays sound through ALSA, which PipeWire and PulseAudio reach through their ALSA
plug-ins. If playback is silent or the status bar says "no sound output device":

1. Make sure the ALSA library is installed (`libasound2`, called `alsa-lib` on Fedora and Arch).
   The deb and rpm packages ask for it.
2. On PipeWire, install `pipewire-alsa`; on PulseAudio, its ALSA plug-in (often in
   `pulseaudio` or `alsa-plugins-pulseaudio`).
3. Check that another program can play sound, then restart Aha Flipbook.

A silent preview does not prevent exporting a soundtrack as WAV. The browser edition cannot export video.

## Video export doesn't work

The browser cannot run ffmpeg. Use an animated image, a PNG sequence or an HTML page instead. See [Exporting and publishing](exporting-and-publish.md).

## Importing a video doesn't work

The web editor cannot import video. Import frames as images and the soundtrack as a separate audio file. See [Importing video](images-and-sound.md#importing-video).

## Aha Flipbook closed unexpectedly

If a recovery copy was saved in this browser, reopen Aha Flipbook on the same site and check **Recover unsaved work**. Choose **Restore** to open the copy as unsaved work, then **Save** to keep it in a file. **Later** leaves the copy available from **File › Recover Autosaved Documents…**. **Discard…** deletes it after confirmation.

If storage was full or site data was cleared, recovery may not be possible. A recovery copy is not a substitute for a saved document.

## Where settings live

Aha Flipbook uses this browser’s site storage. Stable and Nightly have separate preferences and recovery copies. This edition does not import desktop settings.

## Opening files from the desktop

Choose **File › Open** or drag a supported file into the browser tab. Aha Store does not change file associations.

## Other desktop quirks

Desktop-only commands are not available in the web editor.

## The web version

The web version is the same program running in a browser, with some limits:

| Not in the web version yet | What to do |
|---|---|
| Video export | Export a GIF, animated PNG or WebP, a PNG sequence or an HTML page. |
| Installing plug-ins and saving your own templates | Use a built-in template, or open a saved document and use **Save As…** to make a copy. |
| Fonts on your computer | Text uses the built-in faces. |
| XFL folders | Open the `.fla` instead. |
| Large autosaves | The browser keeps only a few MB per site: save often. |
| The stage on the graphics card, and parallel rendering | Large scenes and exports are slower. |

**Save** writes in place after you choose a file in a supported browser. Without a save picker,
Save downloads instead. See [Save your work](getting-started.md#save-your-work).
Exports download the result; a PNG or SVG sequence of several frames downloads as one ZIP. The shortcuts are the desktop ones (F5 inserts a frame; to
reload the page use the browser's button), except Ctrl+N and Ctrl+W, which every browser keeps
for itself: use File › New and File › Close.

## Reporting a bug

When reporting an issue, include the editor version, browser, operating system, steps to reproduce and what happened. Remove private details before sharing screenshots or files. Check Aha Store for updates.

## FAQ

### Is Aha Flipbook free?

Yes. The source is available in the [Aha Flipbook fork](https://github.com/Dauie/aha-anicraft).

### What is the licence?

Aha Flipbook is dual-licensed under the MIT licence or the Apache License 2.0, at your choice. The
licences cover Aha Flipbook itself; the animations you make with it are yours. **Help › Licenses &
Notices** shows the full texts, including those of the fonts and icons Aha Flipbook ships.

### Is Aha Flipbook made by Adobe, or affiliated with Adobe?

No. Aha Flipbook is an independent, open-source project. It is not affiliated with, sponsored by or
endorsed by Adobe. It works the way people who know Adobe Animate expect, and it opens Animate
documents, but none of Adobe's code or assets are in it.

### Can it open my `.fla` files?

Yes: `.fla`, `.xfl` and XFL folders, with layers, keyframes, classic and shape tweens, symbols,
bitmaps, text, sounds, masks, filters and more. Anything that doesn't come across yet is listed in
a report after opening. Motion tweens from Animate files are not imported yet. See
[Opening Animate files](opening-animate-files.md).

### Can it save back to `.fla`?

No. Aha Flipbook saves its own `.anicraft` format. An opened Animate file keeps its name, marked
as imported, but saving always asks for a new `.anicraft` name, so it never overwrites the
original.

### Can it export SWF?

No. Aha Flipbook doesn't export SWF, and browsers no longer play it anyway. For the web, use **File › Export › Export HTML Canvas…**, which plays your movie, buttons and
scripts in any browser. Aha Flipbook also exports animated GIF, animated PNG and
WebP, Lottie, sprite sheets, SVG and PNG frames and sequences, and audio as WAV.

### Does ActionScript work?

Partly. Frame scripts in ActionScript 3.0 that control the timeline (stop, play, go to a frame or
label), respond to mouse and keyboard events, and use simple logic run in Test Movie and the HTML
canvas export. Scripts that use more than that are kept with the document but don't run, and the
Actions panel says why. See [Interactivity](interactivity.md).

### Which systems does it run on?

Windows, macOS, Linux and FreeBSD, and a web version that runs in a browser. It has been tested
most on Windows so far.

### Is it ready for production work?

Not yet. Aha Flipbook is an early alpha: much works, but expect rough edges, and save often. The
honest, detailed status is in the project's roadmap on GitHub.

### Can I open several documents at once?

Yes. Each open document has a tab below the menu bar, and you can copy artwork from one and
paste it into another. See [Document tabs](workspace.md#document-tabs).

### Is the interface available in my language?

Not yet. The interface is ready for translation, but it is in English only today. See
[Interface languages](preferences-shortcuts-accessibility.md).

### Can an AI assistant use Aha Flipbook?

Yes, if you want it to. `anicraft-cli mcp` lets an assistant that supports the Model Context
Protocol draw, animate and export through Aha Flipbook's commands. It is never on unless you set it
up, and it reads and writes files only in the folders you name when you do. See [Working headless](working-headless.md).
