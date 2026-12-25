// loop.c in Java, run from its source: java Loop.java FRAMES OUT
import java.io.RandomAccessFile;
import java.lang.management.ManagementFactory;
import java.nio.channels.FileChannel;
import java.util.Arrays;

class Loop {
    static final int W = 2352, H = 1518;
    static final float[][] C = {{0, 176, 255}, {255, 94, 135}, {168, 112, 255}};
    static final byte[] row = new byte[W * H * 4];

    static void frame(int i) {
        byte[] p = row;
        for (int y = 0, o = 0; y < H; y++) for (int x = 0; x < W; x++, o += 4) {
            float v = (float) (x + y + 8 * i) / 900;
            v = Math.abs(2 * (v - (int) v) - 1);
            p[o] = (byte) (int) (13 + 77 * v); p[o + 1] = (byte) (int) (7 + 33 * v); p[o + 2] = (byte) (int) (24 + 136 * v); p[o + 3] = -1;
        }
        for (int j = 0; j < 1000; j++) {
            float x = j * 37 % W + 40 * (float) Math.sin(i / 20f + j), y = j * 91 % H + 40 * (float) Math.cos(i / 25f + j);
            for (int v = (int) Math.max(0, y - 7); v < Math.min(H, y + 8); v++) for (int u = (int) Math.max(0, x - 7); u < Math.min(W, x + 8); u++) {
                float k = Math.min(1, Math.max(0, 6.5f - (float) Math.sqrt((u - x) * (u - x) + (v - y) * (v - y)))) * .8f;
                for (int n = 0, o = (v * W + u) * 4; n < 3; n++) { int q = p[o + n] & 255; p[o + n] = (byte) (int) (q + (C[j % 3][n] - q) * k); }
            }
        }
    }

    public static void main(String[] a) throws Exception {
        int n = Integer.parseInt(a[0]);
        var map = new RandomAccessFile(a[1], "rw").getChannel().map(FileChannel.MapMode.READ_WRITE, 0, W * H * 4);
        if (n == 0) { frame(0); map.put(0, row); return; }
        var os = (com.sun.management.OperatingSystemMXBean) ManagementFactory.getOperatingSystemMXBean();
        double[] ms = new double[n];
        long c = os.getProcessCpuTime();
        for (int i = 0; i < n; i++) { long t = System.nanoTime(); frame(i); map.put(0, row); ms[i] = (System.nanoTime() - t) / 1e6; }
        double used = (os.getProcessCpuTime() - c) / 1e6 / n;
        Arrays.sort(ms);
        System.out.printf("{\"ms\":%.2f,\"p95\":%.2f,\"cpu\":%.2f}%n", ms[n / 2], ms[n * 95 / 100], used);
    }
}
