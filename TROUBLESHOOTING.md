# Troubleshooting

Use this guide when facetidy does not start, cannot scan a photo library, or groups faces in a way you did not expect. Test with a small folder of copies first, never with your only copy of a photo library.

## Record your setup first

Note your facetidy version or commit, operating system, whether you used the app or the engine directly, and the size and format of the test photos. Keep the exact error message, with private folder names removed.

## The app does not start

1. Start facetidy again and note whether the failure happens before or after you choose a library.
2. If you built facetidy yourself, confirm that the app and engine were built from the same commit.
3. Temporarily move local settings aside and start with defaults. Restore settings one group at a time to find the value that causes the failure.
4. Check that the folders facetidy needs for its library data and cache are writable by your user account.

## Scanning finds no photos or stops early

- Confirm that the selected folder is the one you intended and that the photos have finished copying or syncing.
- Test with a few common image files in a new folder. If those scan correctly, add the original folders back in small groups.
- Look for locked files, read only files, and files that another photo application is still writing.
- Note the file format and size of any photo where scanning stops. A single damaged image should not be mistaken for a whole library problem.

## Face grouping looks wrong

- Check whether the same person appears under very different lighting, ages, or image quality. Those cases are harder to group reliably.
- Review a small set of photos by hand before changing thresholds or settings for a large library.
- Confirm that duplicate copies and edited versions of the same photo are not making the result look larger or more divided than it is.
- Record one clear example of a wrong grouping, using photos you have permission to share or a description that does not identify anyone.

## Reporting a problem

Open an issue with the setup details above, the steps to reproduce the problem, the expected result, and the actual result. Do not attach private family photos to a public issue. A small set of sample images that you may share, or a precise description of the formats and counts involved, is usually enough.
