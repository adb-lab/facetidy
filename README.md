<h1 align="center">🧑‍🤝‍🧑 FaceTidy</h1>

<p align="center"><b>Sorts your photos and videos by the people in them.</b><br>
Free. Open source. Runs on your own PC — nothing is uploaded anywhere. 🔒</p>

<p align="center"><a href="https://github.com/adb-lab/facetidy/releases/latest/download/FaceTidy.exe"><b>⬇️ Download for Windows</b></a> &nbsp;·&nbsp; <a href="https://adb-lab.github.io/facetidy/">🌐 Website</a> &nbsp;·&nbsp; <a href="CONTRIBUTING.md">🤝 Help build it</a></p>

https://github.com/user-attachments/assets/6a360d18-e297-47fc-9a51-a6880e2009bc

<p align="center"><sub>▶️ Press play for the one-minute explainer, with a narrator, music and sound. 🔊<br>If it does not play, <a href="https://github.com/adb-lab/facetidy/raw/main/docs/facetidy-explainer.mp4">download the video</a>.</sub></p>

## 📸 Take a look

<p align="center">
  <img src="docs/screenshots/people.jpg" alt="The People page: one card per person, with a count of photos, videos and faces" width="900"><br>
  <sub>Everyone in your library on one page. The people here are drawn — this is a made-up demo library, not anyone's real photos.</sub>
</p>

| | |
|---|---|
| <img src="docs/screenshots/person.jpg" alt="One person's page with every face found" width="440"><br>👤 **One person, every photo.** All of Mia's faces in one place. | <img src="docs/screenshots/same-person.jpg" alt="The Same person? page comparing two groups" width="440"><br>🔀 **Same person?** Leo with and without a cap: merge in one click. |
| <img src="docs/screenshots/viewer.jpg" alt="A photo open in the viewer with the face marked" width="440"><br>🖼️ **See the whole photo.** The face it found is marked, the path is shown. | <img src="docs/screenshots/sort.jpg" alt="The Sort dialog showing how many files go into each folder" width="440"><br>📂 **Sort into folders.** You see exactly what will move before it moves. |
| <img src="docs/screenshots/light-craft.jpg" alt="Light Craft: sliders for light and colour" width="440"><br>🎚️ **Light Craft.** Light and colour, ready-made looks, Auto. | <img src="docs/screenshots/photo-craft.jpg" alt="Photo Craft: a crop frame over a photo" width="440"><br>✂️ **Photo Craft.** Crop, turn, mirror, straighten, heal a spot. |
| <img src="docs/screenshots/video-craft.jpg" alt="Video Craft: a filmstrip with the part to keep selected" width="440"><br>🎬 **Video Craft.** Drag the two ends to cut a clip, or save one frame. | 🔒 **All of this runs on your own PC.**<br>No account, no cloud, no upload. |

---

## 🤔 What is it?

Most of us have years of photos spread over old phones, old laptops and backup drives, in folders nobody understands any more (`New folder (3)`, anyone?).

**FaceTidy looks at every photo and video, finds the faces, and puts the same person together.** You type a name once per person, press **Sort**, and your photos are moved into tidy folders — one per person.

It is a small Windows app. It opens as a page in your browser, but it runs **only on your own computer**. No account, no cloud, no subscription.

> 🩸 + 🦀 **Built with [Blood](https://github.com/anomalyco/blood) and [Rust](https://www.rust-lang.org/).**
> The app itself — the local server, the sorting, the photo editing maths — is written in **Blood**.
> The face engine — reading photos and videos, finding faces, comparing them — is written in **Rust**.

## 🔎 Is this what you are looking for?

FaceTidy is a good fit if you want to:

- 📂 **sort photos by face on Windows**, into one real folder per person
- 🔒 group faces **offline**, as an alternative to the face groups in Google Photos
- 💽 clean up an old backup drive with thousands of mixed photos and videos
- 👤 find every photo **and video** of one person
- 🧰 use a small **digiKam alternative** just for people (digiKam is a full photo manager and does far more)

It is not a backup tool, a cloud gallery or a phone app.

## ✨ What it can do

| | Feature | In plain words |
|---|---|---|
| 🔍 | **Scan** | Pick one folder, a few folders, or a whole drive. Photos **and** videos. |
| 👥 | **Group** | The same face ends up in the same group, automatically. |
| ✏️ | **Name** | Type a name under a group. "Same person?" suggestions help you merge groups in one click. |
| 📂 | **Sort** | Moves photos into folders named after each person. Photos with several named people go into a `_Together` folder. You choose whether empty folders are removed. |
| 🎚️ | **Light Craft** | Fix light and colour: exposure, contrast, highlights, shadows, warmth, saturation, sharpen, ready-made looks and an Auto button. |
| ✂️ | **Photo Craft** | Crop, turn, mirror, straighten, and heal a small spot. |
| 🎬 | **Video Craft** | Cut a clip out of a video, or save one frame as a photo. |
| 🗑️ | **Delete safely** | See exactly what will go before it goes, then hold to confirm. |
| 💾 | **Filter by drive or folder** | Look at one drive or one folder at a time. |

**The editors never change your original.** They always save a new copy next to it, such as `holiday (edited).jpg`.

## 🔒 Your photos stay yours

- Everything runs on your PC. The page you see is served from your own computer (`127.0.0.1`).
- FaceTidy does not upload photos, faces or names, and it has no account system and no tracking.
- Scanning only **reads** your files. Files that live only in the cloud (OneDrive "online-only") are skipped, so nothing is downloaded behind your back.
- Your list of names is a plain file on your own disk.

## 🚀 Get started (for everyone)

1. Download **`FaceTidy.exe`** from the [Releases page](../../releases) (if there is no release yet, see "Build it yourself" below).
2. Double-click it. The first start sets itself up in your user folder, adds a shortcut to the Desktop and Start menu, and opens the page in your browser.
3. Press **Scan** and choose where your photos are.
4. Give the groups names, then press **Sort** when you are happy.

**Good to know**

- 🪟 Windows 10 or 11, 64-bit.
- 🔁 Did you use this app when it was called **Face Grouper**? Just open the new `FaceTidy.exe`. It keeps using your old folder, so your names and groups stay.
- 🎞️ Videos and Video Craft need **FFmpeg**, a free video tool. Install it once with: `winget install Gyan.FFmpeg.Essentials`
- 🛡️ The file is not signed with a paid certificate, so Windows may show a "Windows protected your PC" notice the first time. That is normal for small free apps; build it yourself if you prefer.
- 📦 It needs the Microsoft Visual C++ runtime, which most PCs already have.

## ⚡ How fast is it?

Real runs on one laptop (Ryzen 5 7640HS), photos on a USB drive, 25–26 December 2026:

| | Photos | Time | Speed |
|---|---|---|---|
| 🦀 **FaceTidy** face scan | 21,117 | about 17 minutes | **about 1,240 a minute** |
| digiKam 9.2 face scan | 62,331 | about 5 hours 50 minutes | about 180 a minute |

Please read these fairly: it is one run of each, on one PC, and the two sets of photos were not the same. FaceTidy used only the processor, no graphics card. Your speed depends on your PC and your drive. If you time it on yours, [tell us](../../issues) — numbers only, no photos.

## 🧠 How it works

```
 your photos and videos
          │  (only read)
          ▼
 🦀 Rust face engine ──► finds faces (YuNet) ──► measures each face (SFace)
          │
          ▼
 🩸 Blood app ──► groups similar faces ──► shows the page in your browser
          │
          ▼
 you name the groups ──► Sort moves the files into folders per person
```

1. **Find** — the Rust engine opens each photo (and takes frames from each video with FFmpeg) and finds the faces with a small model called YuNet.
2. **Measure** — each face is turned into a list of 128 numbers with a model called SFace. Faces of the same person get similar numbers.
3. **Group** — the Blood app compares those numbers and puts similar faces into the same group.
4. **Name and sort** — you name the groups in the page; Sort moves the files and keeps a record so the page still knows where everything is.
5. **Edit** — Light Craft and Photo Craft do their pixel maths in Blood; Video Craft drives FFmpeg.

Both models run on your processor through a pure-Rust library ([rten](https://github.com/robertknight/rten)). No graphics card and no internet connection are needed.

## 🛠️ Build it yourself (for developers)

You need:

- **Blood 0.0.23** — see the [Blood repository](https://github.com/anomalyco/blood) for how to install it (it also needs LLVM/clang on your PATH).
- **Rust** (stable). The project is developed and tested with the `stable-x86_64-pc-windows-gnu` toolchain.
- **PowerShell** on Windows 10/11.

```powershell
# 1. get the two face models (about 37 MB, checked against known SHA-256 values)
.\scripts\get-models.ps1

# 2. build the engine, the app, and pack everything into one FaceTidy.exe
.\scripts\build.ps1
```

The result is `dist\FaceTidy.exe` — the app, the engine, both models and the page in **one file**.

Working on it day to day:

```powershell
cd app
blood check          # type-check the Blood code
blood test           # run the Blood tests
```

```powershell
# run the app straight from the source tree, on a throwaway data folder
.\dist\facetidy-app.exe serve --data .\scratch\data --port 8795 --ui .\app\ui.html --engine .\dist\facetidy-engine.exe
```

To use the face engine by itself, see the [engine command line guide](docs/engine.md).

### 🗂️ What is where

| Folder | What is in it |
|---|---|
| `app/` | 🩸 The Blood app: local web server (`server.blood`), scanning (`scan.blood`), grouping (`cluster.blood`), sorting into folders (`arrange.blood`), safe delete (`delete.blood`), the editors (`craft.blood`, `edit.blood`, `clip.blood`), the one-file packer (`pack.blood`) and the page itself (`ui.html`). |
| `engine/` | 🦀 The Rust face engine: reads photos and videos, finds and measures faces, and turns photos into raw pixels and back for the editors. |
| `tests/` | End-to-end tests in Python that drive the real app on made-up pictures. |
| `scripts/` | Model download and build scripts. |
| `docs/` | The [website](https://adb-lab.github.io/facetidy/), the explainer video and the pictures for this page. |

### ✅ Tests

```powershell
cd app; blood test; cd ..
python tests\pretend.py    .\scratch .\dist\FaceTidy.exe .\app\ui.html
python tests\craft_test.py .\scratch .\dist\FaceTidy.exe .\app\ui.html .\dist\facetidy-engine.exe .\models
```

The Python tests need Python 3 with **Pillow** (`pip install pillow`), and `craft_test.py` also needs **FFmpeg** on your PATH (it makes its own test video).

`tests\scan_sort.py` also needs a folder of **your own** sample photos with faces (they are only read and copied). No photos are shipped in this repository, on purpose.

⚠️ The tests create, move and delete files inside the scratch folder you give them. Always point them at an empty throwaway folder — never at your real photos.

## 🤝 Contributing

Everyone is welcome — whether you fix a typo, report a bug, improve the look, or add a feature. Read [CONTRIBUTING.md](CONTRIBUTING.md) to get going. New here? Start with a [good first issue](https://github.com/adb-lab/facetidy/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22). Ideas that would help a lot:

- 🐧 macOS and Linux support (the shortcut and recycle-bin parts are Windows-only today)
- 🌍 Translations of the page
- ⚡ Faster scanning and smarter grouping
- 🧪 More tests

One firm rule: **never put real photos, faces, names or personal file paths in an issue, a pull request or a test.** Use drawings or made-up pictures.

## ⚠️ Honest limits

- Blood is a very young language (pre-alpha), so the app may need changes when Blood changes.
- Face grouping is good but not perfect: expect to merge a few groups by hand, and children's faces change a lot over the years.
- Edited photos are always saved as JPEG.
- It reads JPG, PNG, WebP, TIFF, BMP, GIF and iPhone HEIC photos.
- Windows only for now.
- Please use face grouping only on photos you have the right to organise, and respect the people in them.

## 📜 Licence

FaceTidy is free software under the [MIT licence](LICENSE).
The parts it builds on have their own licences — see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Made by **ADB Lab** and contributors. 💙
