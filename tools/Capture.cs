using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public class Capture {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int cmd);

    public static string Window(IntPtr h, string dir) {
        ShowWindow(h, 5);
        SetForegroundWindow(h);
        System.Threading.Thread.Sleep(2000);
        RECT r;
        GetWindowRect(h, out r);
        int w = r.Right - r.Left, ht = r.Bottom - r.Top;
        if (w <= 0 || ht <= 0) return "window rect is empty: " + w + "x" + ht;
        using (var bmp = new Bitmap(w, ht))
        using (var g = Graphics.FromImage(bmp)) {
            IntPtr dc = g.GetHdc();
            PrintWindow(h, dc, 2);
            g.ReleaseHdc(dc);
            bmp.Save(System.IO.Path.Combine(dir, "window-print.png"), ImageFormat.Png);
        }
        using (var bmp = new Bitmap(w, ht))
        using (var g = Graphics.FromImage(bmp)) {
            g.CopyFromScreen(r.Left, r.Top, 0, 0, new Size(w, ht));
            bmp.Save(System.IO.Path.Combine(dir, "window-screen.png"), ImageFormat.Png);
        }
        return "captured " + w + "x" + ht + " from (" + r.Left + "," + r.Top + ")";
    }

    public static string Screen(string dir) {
        var b = System.Windows.Forms.Screen.PrimaryScreen.Bounds;
        using (var bmp = new Bitmap(b.Width, b.Height))
        using (var g = Graphics.FromImage(bmp)) {
            g.CopyFromScreen(b.Location, Point.Empty, b.Size);
            bmp.Save(System.IO.Path.Combine(dir, "screen.png"), ImageFormat.Png);
        }
        return "screen " + b.Width + "x" + b.Height;
    }
}
