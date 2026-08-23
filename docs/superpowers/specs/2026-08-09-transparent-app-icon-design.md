# Transparent macOS App Icon

## Goal

Keep the existing HappyClipboard icon artwork and colour treatment, but remove its opaque white background for macOS packaging.

## Deliverables

- A transparent PNG source based on the existing icon artwork.
- A regenerated `icon.icns` for the macOS application bundle.
- A rebuilt Apple Silicon DMG installer.

## Scope

Only app-icon assets and the resulting installer are changed. Application behaviour and source code are not changed.

## Validation

The replacement PNG must contain an alpha channel and transparent corners. The rebuilt DMG must complete successfully and contain the updated icon.
