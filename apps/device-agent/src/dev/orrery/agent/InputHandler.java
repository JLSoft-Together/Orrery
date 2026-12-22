package dev.orrery.agent;

import android.content.ClipData;
import android.os.Build;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.InputEvent;
import android.view.KeyCharacterMap;
import android.view.KeyEvent;
import android.view.MotionEvent;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;

final class InputHandler {
    private static final int MAX_POINTERS = 10;
    private static final int STEP_MS = 8;
    private static final int MAX_SWIPE_MS = 60000;
    private static final int KEYCODE_PASTE = 279;
    private static final int PASTE_RESTORE_MS = 300;

    private static Object manager;
    private static Method injectM;
    private static Method displayM;
    private static boolean displayTried;

    private static final MotionEvent.PointerProperties[] PROPS = new MotionEvent.PointerProperties[MAX_POINTERS];
    private static final MotionEvent.PointerCoords[] COORDS = new MotionEvent.PointerCoords[MAX_POINTERS];
    private static final int[] SLOT_ID = new int[MAX_POINTERS];
    private static int slots;
    private static long touchDownTime;

    static {
        for (int i = 0; i < MAX_POINTERS; i++) {
            PROPS[i] = new MotionEvent.PointerProperties();
            PROPS[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
            COORDS[i] = new MotionEvent.PointerCoords();
            COORDS[i].size = 1f;
        }
    }

    private InputHandler() {}

    static boolean available() {
        try {
            init();
            return injectM != null;
        } catch (Throwable t) {
            return false;
        }
    }

    static synchronized void handle(int tag, Frame.Reader in, Frame.Writer out) throws Exception {
        init();
        switch (tag) {
            case Frame.TAP:
                tap(in.i32(), in.i32());
                break;
            case Frame.TOUCH:
                touch(in.u8(), in.i32(), in.i32(), in.i32(), in.f32());
                break;
            case Frame.SWIPE:
                swipe(in.i32(), in.i32(), in.i32(), in.i32(), in.i32());
                break;
            case Frame.KEY:
                key(in.i32(), in.u8(), in.i32(), in.i32());
                break;
            case Frame.TEXT:
                out.u8(text(in.str()));
                break;
            case Frame.SCROLL:
                scroll(in.i32(), in.i32(), in.f32(), in.f32());
                break;
            default:
                throw new Frame.Unsupported("input tag " + tag);
        }
    }

    private static synchronized void init() throws Exception {
        if (injectM != null) return;
        Class<?> c = null;
        Object inst = null;
        if (Build.VERSION.SDK_INT >= 34) {
            try {
                c = Hidden.cls("android.hardware.input.InputManagerGlobal");
                inst = Hidden.method(c, "getInstance").invoke(null);
            } catch (ReflectiveOperationException | RuntimeException e) {
                c = null;
                inst = null;
            }
        }
        if (inst == null) {
            try {
                c = Hidden.cls("android.hardware.input.InputManager");
                inst = Hidden.method(c, "getInstance").invoke(null);
            } catch (ReflectiveOperationException | RuntimeException e) {
                throw new Frame.Unsupported("InputManager");
            }
        }
        if (inst == null) throw new Frame.Unsupported("InputManager instance");
        try {
            Method m = Hidden.method(c, "injectInputEvent", InputEvent.class, int.class);
            manager = inst;
            injectM = m;
        } catch (NoSuchMethodException e) {
            throw new Frame.Unsupported("injectInputEvent");
        }
    }

    private static void inject(InputEvent ev) throws Exception {
        if (!displayTried) {
            displayTried = true;
            try {
                displayM = Hidden.method(InputEvent.class, "setDisplayId", int.class);
            } catch (NoSuchMethodException e) {
                displayM = null;
            }
        }
        if (displayM != null) {
            try {
                displayM.invoke(ev, 0);
            } catch (ReflectiveOperationException | RuntimeException e) {
                displayM = null;
            }
        }
        try {
            Object r = injectM.invoke(manager, ev, 0);
            if (r instanceof Boolean && !((Boolean) r)) throw new Frame.Fail(Frame.E_FAILED, "inject rejected");
        } catch (InvocationTargetException e) {
            Throwable c = e.getCause();
            throw new Frame.Fail(Frame.E_FAILED, "inject: " + (c == null ? e : c));
        }
    }

    private static void sendMotion(long downTime, int action, int count, int source, int meta) throws Exception {
        MotionEvent ev = MotionEvent.obtain(downTime, SystemClock.uptimeMillis(), action, count, PROPS, COORDS, meta, 0, 1f, 1f, 0, 0, source, 0);
        try {
            inject(ev);
        } finally {
            ev.recycle();
        }
    }

    private static void setSingle(int x, int y, float pressure) {
        PROPS[0].id = 0;
        COORDS[0].x = x;
        COORDS[0].y = y;
        COORDS[0].pressure = pressure;
        COORDS[0].size = 1f;
    }

    private static void tap(int x, int y) throws Exception {
        long t = SystemClock.uptimeMillis();
        setSingle(x, y, 1f);
        sendMotion(t, MotionEvent.ACTION_DOWN, 1, InputDevice.SOURCE_TOUCHSCREEN, 0);
        setSingle(x, y, 0f);
        sendMotion(t, MotionEvent.ACTION_UP, 1, InputDevice.SOURCE_TOUCHSCREEN, 0);
    }

    private static void swipe(int x1, int y1, int x2, int y2, int ms) throws Exception {
        if (ms < 0) ms = 0;
        if (ms > MAX_SWIPE_MS) ms = MAX_SWIPE_MS;
        int steps = Math.max(1, ms / STEP_MS);
        long start = SystemClock.uptimeMillis();
        setSingle(x1, y1, 1f);
        sendMotion(start, MotionEvent.ACTION_DOWN, 1, InputDevice.SOURCE_TOUCHSCREEN, 0);
        for (int i = 1; i <= steps; i++) {
            long due = start + (long) i * ms / steps;
            long wait = due - SystemClock.uptimeMillis();
            if (wait > 0) Thread.sleep(wait);
            float f = (float) i / steps;
            setSingle(Math.round(x1 + (x2 - x1) * f), Math.round(y1 + (y2 - y1) * f), 1f);
            sendMotion(start, MotionEvent.ACTION_MOVE, 1, InputDevice.SOURCE_TOUCHSCREEN, 0);
        }
        setSingle(x2, y2, 0f);
        sendMotion(start, MotionEvent.ACTION_UP, 1, InputDevice.SOURCE_TOUCHSCREEN, 0);
    }

    private static int slotOf(int id) {
        for (int i = 0; i < slots; i++) if (SLOT_ID[i] == id) return i;
        return -1;
    }

    private static void setSlot(int i, int id, int x, int y, float p) {
        SLOT_ID[i] = id;
        PROPS[i].id = id;
        PROPS[i].toolType = MotionEvent.TOOL_TYPE_FINGER;
        COORDS[i].x = x;
        COORDS[i].y = y;
        COORDS[i].pressure = p;
        COORDS[i].size = 1f;
    }

    private static void touch(int action, int id, int x, int y, float p) throws Exception {
        int src = InputDevice.SOURCE_TOUCHSCREEN;
        int idx = slotOf(id);
        switch (action) {
            case 0: {
                if (idx >= 0) {
                    setSlot(idx, id, x, y, p);
                    sendMotion(touchDownTime, MotionEvent.ACTION_MOVE, slots, src, 0);
                    return;
                }
                if (slots >= MAX_POINTERS) throw new Frame.Fail(Frame.E_FAILED, "too many pointers");
                if (slots == 0) touchDownTime = SystemClock.uptimeMillis();
                setSlot(slots, id, x, y, p);
                slots++;
                int a = slots == 1 ? MotionEvent.ACTION_DOWN : MotionEvent.ACTION_POINTER_DOWN | ((slots - 1) << MotionEvent.ACTION_POINTER_INDEX_SHIFT);
                sendMotion(touchDownTime, a, slots, src, 0);
                break;
            }
            case 1: {
                if (idx < 0) return;
                setSlot(idx, id, x, y, p);
                int a = slots == 1 ? MotionEvent.ACTION_UP : MotionEvent.ACTION_POINTER_UP | (idx << MotionEvent.ACTION_POINTER_INDEX_SHIFT);
                try {
                    sendMotion(touchDownTime, a, slots, src, 0);
                } finally {
                    removeSlot(idx);
                }
                break;
            }
            case 2: {
                if (idx < 0) return;
                setSlot(idx, id, x, y, p);
                sendMotion(touchDownTime, MotionEvent.ACTION_MOVE, slots, src, 0);
                break;
            }
            case 3: {
                if (slots == 0) return;
                try {
                    sendMotion(touchDownTime, MotionEvent.ACTION_CANCEL, slots, src, 0);
                } finally {
                    slots = 0;
                }
                break;
            }
            default:
                throw new Frame.Fail(Frame.E_FAILED, "bad touch action " + action);
        }
    }

    private static void removeSlot(int idx) {
        for (int i = idx; i < slots - 1; i++) {
            setSlot(i, SLOT_ID[i + 1], (int) COORDS[i + 1].x, (int) COORDS[i + 1].y, COORDS[i + 1].pressure);
        }
        slots--;
    }

    private static void sendKey(long downTime, int action, int code, int repeat, int meta) throws Exception {
        KeyEvent ev = new KeyEvent(downTime, SystemClock.uptimeMillis(), action, code, repeat, meta, KeyCharacterMap.VIRTUAL_KEYBOARD, 0, 0, InputDevice.SOURCE_KEYBOARD);
        inject(ev);
    }

    private static void key(int code, int action, int meta, int repeat) throws Exception {
        long t = SystemClock.uptimeMillis();
        if (repeat < 0) repeat = 0;
        if (repeat > 1000) repeat = 1000;
        if (action == 1) {
            sendKey(t, KeyEvent.ACTION_DOWN, code, repeat, meta);
        } else if (action == 2) {
            sendKey(t, KeyEvent.ACTION_UP, code, 0, meta);
        } else if (action == 0) {
            sendKey(t, KeyEvent.ACTION_DOWN, code, 0, meta);
            for (int r = 1; r <= repeat; r++) sendKey(t, KeyEvent.ACTION_DOWN, code, r, meta);
            sendKey(t, KeyEvent.ACTION_UP, code, 0, meta);
        } else {
            throw new Frame.Fail(Frame.E_FAILED, "bad key action " + action);
        }
    }

    static void pasteKey() throws Exception {
        init();
        key(KEYCODE_PASTE, 0, 0, 0);
    }

    private static boolean typeable(String s) {
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (!((c >= 32 && c < 127) || c == '\n')) return false;
        }
        return true;
    }

    private static int text(String s) throws Exception {
        if (s.isEmpty()) return 0;
        if (typeable(s)) {
            KeyEvent[] evs = KeyCharacterMap.load(KeyCharacterMap.VIRTUAL_KEYBOARD).getEvents(s.toCharArray());
            if (evs != null) {
                for (KeyEvent e : evs) {
                    e.setSource(InputDevice.SOURCE_KEYBOARD);
                    inject(e);
                }
                return 0;
            }
        }
        ClipData old = null;
        try {
            old = ClipboardHandler.getClip();
        } catch (Frame.Fail e) {
            old = null;
        }
        ClipboardHandler.set(s);
        try {
            pasteKey();
            Thread.sleep(PASTE_RESTORE_MS);
        } finally {
            try {
                ClipboardHandler.restore(old);
            } catch (Frame.Fail e) {
                old = null;
            }
        }
        return 1;
    }

    private static void scroll(int x, int y, float h, float v) throws Exception {
        long t = SystemClock.uptimeMillis();
        PROPS[0].id = 0;
        PROPS[0].toolType = MotionEvent.TOOL_TYPE_MOUSE;
        COORDS[0].clear();
        COORDS[0].x = x;
        COORDS[0].y = y;
        COORDS[0].setAxisValue(MotionEvent.AXIS_HSCROLL, h);
        COORDS[0].setAxisValue(MotionEvent.AXIS_VSCROLL, v);
        try {
            sendMotion(t, MotionEvent.ACTION_SCROLL, 1, InputDevice.SOURCE_MOUSE, 0);
        } finally {
            PROPS[0].toolType = MotionEvent.TOOL_TYPE_FINGER;
            COORDS[0].clear();
            COORDS[0].size = 1f;
        }
    }
}
