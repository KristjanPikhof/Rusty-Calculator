# Desktop reference

Use the Windows XP Luna calculator, not a modern resizable calculator, as the visual reference. The title identifies the rebuild as **Rusty Calculator**. The frame and controls are drawn in Rust. The original [calculator icon](assets/rusty-calculator.svg) uses a blue case, a green LCD and an orange equals key. The app does not load a screenshot or Windows theme assets.

- **Standard:** [Windows XP Pro capture, Guidebook Gallery](https://www.guidebookgallery.org/pics/gui/applications/office/calculator/winxppro.png). At 260 × 260 logical pixels, the white display starts at (11, 51), the clear row at y=87 and the keypad at y=123. Preserve the separate memory column.
- **Scientific:** the [ReactOS legacy dialog](https://github.com/reactos/reactos/blob/2f40c31e5e7cbee91ebfa69e0c4394455198c664/base/applications/calc/lang/en-US.rc#L5-L147) is a layout cross-check, not an original XP capture. Keep the 1 + 3 + 1 + 6 key groups and swap angle units for word widths outside decimal mode.
- **Appearance:** use the ivory `#ECE9D8` face, thin `#003C74` button borders and `#7F9DB9` display border. Apply red to memory and arithmetic, blue to digits, and magenta to scientific functions. Show key feedback on hover, focus and press. Use egui’s bundled fonts rather than requiring Windows fonts.
