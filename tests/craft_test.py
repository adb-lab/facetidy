# End-to-end test of the editors (Light Craft, Photo Craft, Video Craft) on made-up pictures and a made-up video.
# Everything lives in a throwaway folder inside the scratch folder; no real photo is read.
import json, os, sys, shutil, time, subprocess, hashlib, io, math, urllib.request, urllib.error
from PIL import Image, ImageChops, ImageStat, ImageDraw
sc, exe, ui, engine, models = [os.path.normpath(a) for a in sys.argv[1:6]]
stamp = time.strftime('%H%M%S')
root = os.path.join(sc, 'craft-' + stamp); lib = os.path.join(root, 'lib'); data = os.path.join(root, 'data'); app = os.path.join(root, 'app')
os.makedirs(os.path.join(lib, 'pics')); os.makedirs(os.path.join(lib, 'vids')); os.makedirs(app)
shutil.copy2(engine, os.path.join(app, 'facetidy-engine.exe')); shutil.copytree(models, os.path.join(app, 'models'))

def gradient(w, h):
    im = Image.new('RGB', (w, h)); px = im.load()
    for y in range(h):
        for x in range(w):
            px[x, y] = (int(40 + 170 * x / (w - 1)), int(60 + 150 * y / (h - 1)), int(120 + 60 * math.sin(x / 90.0) * math.cos(y / 70.0)))
    return im
# 1: a plain landscape picture, 2: the same kind stored sideways (the camera's "turn me" note), 3: one with a dark dot to heal
a = gradient(1600, 1200); ex = Image.Exif(); ex[0x0132] = '2019:05:04 10:11:12'; a.save(os.path.join(lib, 'pics', 'a.jpg'), quality=95, exif=ex)
b = gradient(1200, 800); ex2 = Image.Exif(); ex2[0x0112] = 6; b.save(os.path.join(lib, 'pics', 'b.jpg'), quality=95, exif=ex2)
c = gradient(1400, 1000); clean = c.copy(); d = ImageDraw.Draw(c); d.ellipse((690, 490, 710, 510), fill=(10, 10, 10)); c.save(os.path.join(lib, 'pics', 'c.png')); clean.save(os.path.join(root, 'c-clean.png'))
# 4: a drawn face as an iPhone stores it: HEIC, sideways, with the turn written twice (in the file and in the camera's note), 5: a JPEG that is called .heic
shutil.copy2(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'made-up-face.heic'), os.path.join(lib, 'pics', 'd.heic'))
shutil.copy2(os.path.join(lib, 'pics', 'a.jpg'), os.path.join(lib, 'pics', 'e.heic'))
vid = os.path.join(lib, 'vids', 'v.mp4')
subprocess.run(['ffmpeg', '-hide_banner', '-loglevel', 'error', '-f', 'lavfi', '-i', 'testsrc2=size=1280x720:rate=30:duration=40', '-f', 'lavfi', '-i', 'sine=frequency=440:duration=40',
                '-c:v', 'libx264', '-preset', 'ultrafast', '-g', '60', '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-shortest', vid], check=True)
sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest()
before = {p: sha(os.path.join(lib, p)) for p in ('pics/a.jpg', 'pics/b.jpg', 'pics/c.png', 'pics/d.heic', 'pics/e.heic', 'vids/v.mp4')}

port = 8795; base = f'http://127.0.0.1:{port}'
srv = subprocess.Popen([exe, 'serve', '--data', data, '--port', str(port), '--ui', ui, '--engine', os.path.join(app, 'facetidy-engine.exe')], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(1.5)
fails = []
def check(name, ok, extra=''):
    print(('PASS ' if ok else 'FAIL ') + name + (('  ' + str(extra)) if extra and not ok else ''))
    if not ok: fails.append(name)
def call(path, body=None, origin=None, raw=False):
    req = urllib.request.Request(base + path, data=None if body is None else json.dumps(body).encode(), headers={'Content-Type': 'application/json', 'Origin': origin or base})
    try:
        r = urllib.request.urlopen(req, timeout=300); d = r.read(); return r.status, (d if raw else json.loads(d))
    except urllib.error.HTTPError as e:
        return e.code, json.loads(e.read() or b'{}')
PLAIN = dict(exposure=0, contrast=0, highlights=0, shadows=0, whites=0, blacks=0, temp=0, tint=0, saturation=0, vibrance=0, sharpen=0, vignette=0, turns=0, flip=False, angle=0, crop=[], spots=[])
def look(**kw):
    d = dict(PLAIN); d.update(kw); return d
def preview(photo, lk, cropped=True):
    t = time.time(); code, d = call('/api/edit/preview', {'photo': photo, 'look': lk, 'cropped': cropped}, raw=True)
    if code != 200: return None, 0
    return Image.open(io.BytesIO(d)).convert('RGB'), time.time() - t
def diff(x, y): return max(ImageStat.Stat(ImageChops.difference(x, y)).mean)
def mean(x): return sum(ImageStat.Stat(x).mean) / 3
try:
    code, s = call('/api/scan/start', {'roots': [lib], 'gen': 0}); check('scan of the made-up library starts', code == 200 and s.get('running'), s)
    t = time.time()
    while time.time() - t < 240:
        code, s = call('/api/scan')
        if not s['running']: break
        time.sleep(1)
    check('scan finished', s.get('ok') and s.get('new_files') == 6, s)
    ids = {}; recs = {}
    for n, line in enumerate(open(os.path.join(data, 'faces.jsonl'), encoding='utf-8')):
        rec = json.loads(line); ids[os.path.basename(rec.get('path') or rec.get('p'))] = n; recs[n] = rec
    A, B, C, V = ids['a.jpg'], ids['b.jpg'], ids['c.png'], ids['v.mp4']
    D, E = ids['d.heic'], ids['e.heic']

    # ---- iPhone photo (HEIC)
    check('the drawn face in the HEIC is found', (recs[D]['w'], recs[D]['h'], len(recs[D]['f'])) == (900, 1200, 1), {k: recs[D].get(k) for k in ('w', 'h', 'err')})
    code, h = call('/photo?id=%d' % D, raw=True); seen = Image.open(io.BytesIO(h)) if code == 200 else None
    check('the page gets the HEIC as an upright JPEG', seen is not None and seen.format == 'JPEG' and seen.size == (900, 1200), h[:60])
    if seen: check('sky is above the sand', seen.convert('RGB').getpixel((40, 100))[2] > 200 and seen.convert('RGB').getpixel((40, 1150))[2] < 190, (seen.getpixel((40, 100)), seen.getpixel((40, 1150))))
    code, o = call('/api/edit/open', {'photo': D}); check('HEIC opens upright in the editor', code == 200 and (o['w'], o['h']) == (900, 1200), o)
    code, sv = call('/api/edit/save', {'photo': D, 'look': look()}); im = Image.open(sv['path']) if code == 200 else None
    check('edited HEIC is saved as an upright JPEG with its date', im is not None and os.path.basename(sv['path']) == 'd (edited).jpg' and im.size == (900, 1200) and im.getexif().get(0x0112, 1) == 1 and im.getexif().get(0x0132) == '2019:05:04 10:11:12', sv)
    code, o = call('/api/edit/open', {'photo': E}); check('a JPEG called .heic opens too', code == 200 and (o['w'], o['h']) == (1600, 1200), o)
    face = next((i for i in range(9) if call('/api/face?id=%d' % i)[1].get('photo') == D), 0)
    code, r = call('/api/move', {'faces': [face], 'name': 'Drawn'}); gen = call('/api/summary')[1]['gen']; into = os.path.join(root, 'sorted')
    code, pv = call('/api/sort/preview', {'root': into, 'gen': gen}); check('sort would move the HEIC', code == 200 and pv['to_move'] == 1, pv)
    code, so = call('/api/sort', {'root': into, 'expect': 1, 'gen': gen}); check('HEIC is sorted into the folder of its person', code == 200 and so['moved'] == 1 and os.path.exists(os.path.join(into, 'Drawn', 'd.heic')), so)
    code, ub = call('/api/sort/undo', {'list': so.get('list', ''), 'gen': so.get('gen')}); check('and put back', code == 200 and ub['back'] == 1 and os.path.exists(os.path.join(lib, 'pics', 'd.heic')), ub)

    # ---- opening
    code, o = call('/api/edit/open', {'photo': A}); check('photo opens', code == 200 and (o['w'], o['h'], o['pw'], o['ph']) == (1600, 1200, 1400, 1050), o)
    code, o2 = call('/api/edit/open', {'photo': B}); check('sideways photo opens upright', code == 200 and (o2['w'], o2['h']) == (800, 1200), o2)
    code, e = call('/api/edit/open', {'photo': V}); check('a video is refused by the photo editor', code == 400, e)
    code, e = call('/api/edit/open', {'photo': 999}); check('unknown photo refused', code == 400, e)
    code, e = call('/api/edit/open', {'photo': A}, origin='http://evil.example'); check('other site refused', code == 403, e)

    # ---- light and colour
    plain, took = preview(A, look()); small = a.resize((1400, 1050), Image.LANCZOS)
    check('untouched preview is the photo itself', plain is not None and plain.size == (1400, 1050) and diff(plain, small) < 2.5, plain and diff(plain, small))
    again, took = preview(A, look(exposure=0.4)); print('     one preview took %.0f ms' % (took * 1000))
    check('exposure up makes it brighter', mean(again) > mean(plain) + 15)
    check('exposure down makes it darker', mean(preview(A, look(exposure=-0.4))[0]) < mean(plain) - 15)
    grey = preview(A, look(saturation=-1))[0]; r, g, bl = grey.split()
    check('saturation at the bottom gives grey', diff(r, g) < 1.01 and diff(g, bl) < 1.01)
    warm = preview(A, look(temp=0.6))[0]; ws = ImageStat.Stat(warm).mean; ps = ImageStat.Stat(plain).mean
    check('warmer adds red and takes blue', ws[0] > ps[0] + 3 and ws[2] < ps[2] - 3, (ws, ps))
    con = preview(A, look(contrast=0.8))[0]
    check('contrast spreads the values', max(ImageStat.Stat(con).stddev) > max(ImageStat.Stat(plain).stddev) + 3)
    sh = preview(A, look(shadows=0.8))[0]; dark = plain.crop((0, 0, 200, 200)); dark2 = sh.crop((0, 0, 200, 200))
    check('shadows up lifts the dark corner', mean(dark2) > mean(dark) + 4, (mean(dark), mean(dark2)))
    vg = preview(A, look(vignette=0.8))[0]
    check('edge darkening leaves the middle alone', mean(vg.crop((0, 0, 100, 100))) < mean(plain.crop((0, 0, 100, 100))) - 10 and abs(mean(vg.crop((650, 475, 750, 575))) - mean(plain.crop((650, 475, 750, 575)))) < 1.5)
    sp = preview(C, look(sharpen=1))[0]; cp = preview(C, look())[0]
    check('sharpening raises edge contrast', ImageStat.Stat(sp.crop((640, 440, 760, 560))).stddev[0] > ImageStat.Stat(cp.crop((640, 440, 760, 560))).stddev[0])

    # ---- crop, turn, mirror, straighten
    t1 = preview(A, look(turns=1))[0]; check('quarter turn right is exact', t1.size == (1050, 1400) and diff(t1, plain.transpose(Image.ROTATE_270)) == 0)
    t3 = preview(A, look(turns=3))[0]; check('quarter turn left is exact', diff(t3, plain.transpose(Image.ROTATE_90)) == 0)
    t2 = preview(A, look(turns=2))[0]; check('half turn is exact', diff(t2, plain.transpose(Image.ROTATE_180)) == 0)
    fl = preview(A, look(flip=True))[0]; check('mirror is exact', diff(fl, plain.transpose(Image.FLIP_LEFT_RIGHT)) == 0)
    cr = preview(A, look(crop=[0.25, 0.2, 0.75, 0.8]))[0]; check('crop is exact', cr.size == (700, 630) and diff(cr, plain.crop((350, 210, 1050, 840))) == 0, cr.size)
    whole = preview(A, look(crop=[0.25, 0.2, 0.75, 0.8]), cropped=False)[0]; check('crop frame view shows the whole picture', whole.size == (1400, 1050))
    st = preview(A, look(angle=8))[0]
    z = math.cos(math.radians(8)) + (1400 / 1050) * math.sin(math.radians(8)); want = (int(1400 / z + 0.001), int(1050 / z + 0.001))
    ref = plain.rotate(8, resample=Image.BICUBIC, center=(700, 525)).crop(((1400 - want[0]) // 2, (1050 - want[1]) // 2, (1400 - want[0]) // 2 + want[0], (1050 - want[1]) // 2 + want[1]))
    check('straighten tilts and trims the corners', st.size == want and diff(st, ref) < 3, (st.size, want, st.size == want and diff(st, ref)))

    # ---- heal
    code, oc = call('/api/edit/open', {'photo': C})
    healed = preview(C, look(spots=[dict(x=0.5, y=0.5, r=0.016)]))[0]
    good = clean.resize(healed.size, Image.LANCZOS); box = (675, 475, 725, 525)
    check('the dot is there before healing', diff(cp.crop(box), good.crop(box)) > 8)
    check('healing removes the dot', diff(healed.crop(box), good.crop(box)) < 4, diff(healed.crop(box), good.crop(box)))
    far = ImageChops.difference(healed, cp); far.paste((0, 0, 0), (640, 440, 760, 560))
    check('healing changes nothing far from the spot', far.getbbox() is None)

    # ---- saving
    lk = look(exposure=0.3, saturation=0.3, turns=1, crop=[0.1, 0.1, 0.9, 0.9], sharpen=0.3)
    shown = preview(A, lk)[0]
    code, sv = call('/api/edit/save', {'photo': A, 'look': lk}); out = sv.get('path', '')
    check('save answers with the new file', code == 200 and os.path.basename(out) == 'a (edited).jpg' and os.path.dirname(out) == os.path.join(lib, 'pics'), sv)
    if code == 200:
        im = Image.open(out); check('saved photo is full size', im.size == (sv['w'], sv['h']) == (960, 1280), im.size)
        check('saved photo looks like the preview', diff(im.convert('RGB').resize(shown.size, Image.LANCZOS), shown) < 4, diff(im.convert('RGB').resize(shown.size, Image.LANCZOS), shown))
        check('date of the photo is carried over', im.getexif().get(0x0132) == '2019:05:04 10:11:12', dict(im.getexif()))
    code, sv2 = call('/api/edit/save', {'photo': A, 'look': lk}); check('a second save gets its own name', code == 200 and os.path.basename(sv2.get('path', '')) == 'a (edited 2).jpg', sv2)
    code, sv3 = call('/api/edit/save', {'photo': B, 'look': look()}); im3 = Image.open(sv3['path']) if code == 200 else None
    check('sideways photo is saved upright', im3 is not None and im3.size == (800, 1200) and im3.getexif().get(0x0112, 1) == 1, sv3)
    code, sv4 = call('/api/edit/save', {'photo': C, 'look': look(spots=[dict(x=0.5, y=0.5, r=0.016)])})
    if code == 200:
        im4 = Image.open(sv4['path']).convert('RGB'); fb = (650, 450, 750, 550)
        check('full-size heal removes the dot', diff(im4.crop(fb), clean.crop(fb)) < 4, diff(im4.crop(fb), clean.crop(fb)))
    else: check('full-size heal saves', False, sv4)
    code, e = call('/api/edit/save', {'photo': V, 'look': look()}); check('saving a video as a photo is refused', code == 400, e)
    check('no work files left behind', not [f for f in os.listdir(os.path.join(data, 'edit')) if f.endswith(('.raw', '.jpg'))], os.listdir(os.path.join(data, 'edit')))

    # ---- video
    def probe(p):
        r = subprocess.run(['ffprobe', '-v', 'error', '-show_entries', 'format=duration:stream=codec_type', '-of', 'json', p], capture_output=True, text=True)
        j = json.loads(r.stdout); return float(j['format']['duration']), sorted(s['codec_type'] for s in j['streams'])
    def wait_clip(limit=120):
        t = time.time(); top = 0
        while time.time() - t < limit:
            code, v = call('/api/clip'); top = max(top, v.get('pct', 0))
            if not v['running']: return v, top
            time.sleep(0.3)
        return v, top
    code, e = call('/api/clip/start', {'photo': A, 'start': 1, 'end': 3}); check('a photo is refused by the video cutter', code == 400, e)
    code, e = call('/api/clip/start', {'photo': V, 'start': 5, 'end': 5}); check('end before start refused', code == 400, e)
    code, v = call('/api/clip/start', {'photo': V, 'start': 4, 'end': 10, 'exact': False, 'mute': False}); check('fast cut starts', code == 200 and (v.get('running') or v.get('ok')), v)
    v, top = wait_clip(); p1 = v.get('path', '')
    check('fast cut saved next to the video', v.get('ok') and os.path.basename(p1) == 'v (clip 0m04s-0m10s).mp4' and os.path.dirname(p1) == os.path.join(lib, 'vids'), v)
    if v.get('ok'):
        dur, kinds = probe(p1); check('fast cut has the right length and its sound', 5.5 < dur < 8.5 and kinds == ['audio', 'video'], (dur, kinds))
    code, v = call('/api/clip/start', {'photo': V, 'start': 4.5, 'end': 9.5, 'exact': True, 'mute': True}); v, top = wait_clip(); p2 = v.get('path', '')
    check('exact cut saved', v.get('ok') and p2.endswith('.mp4') and p2 != p1, v)
    if v.get('ok'):
        dur, kinds = probe(p2); check('exact cut is exact and silent', abs(dur - 5.0) < 0.15 and kinds == ['video'], (dur, kinds))
    code, v = call('/api/clip/start', {'photo': V, 'start': 4, 'end': 10}); v, top = wait_clip()
    check('same cut again gets its own name', v.get('ok') and os.path.basename(v.get('path', '')) == 'v (clip 0m04s-0m10s 2).mp4', v)
    code, v = call('/api/clip/start', {'photo': V, 'start': 0, 'end': 40, 'exact': True}); time.sleep(0.6)
    code, busy = call('/api/clip/start', {'photo': V, 'start': 1, 'end': 3}); check('second clip refused while one is saving', code == 400, busy)
    code, v = call('/api/clip/stop', {}); v, top = wait_clip(20)
    check('stop ends the cut and leaves no half file', v.get('done') and not v.get('ok') and not os.path.exists(os.path.join(lib, 'vids', 'v (clip 0m00s-0m40s).mp4')), (v, os.listdir(os.path.join(lib, 'vids'))))
    code, fr = call('/api/clip/frame', {'photo': V, 'at': 12.5}); fp = fr.get('path', '')
    check('a frame is saved as a photo', code == 200 and os.path.basename(fp) == 'v (frame 0m12s).jpg' and Image.open(fp).size == (1280, 720), fr)
    code, e = call('/api/reveal/path', {'name': 'C:\\Windows\\notepad.exe'}); check('showing a file outside the library is refused', code == 400, e)
    check('the originals are untouched', all(sha(os.path.join(lib, p)) == h for p, h in before.items()))
finally:
    srv.kill()
print('\nALL PASSED' if not fails else '\nFAILED: ' + ', '.join(fails), '| folder', root)
