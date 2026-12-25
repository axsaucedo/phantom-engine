// Core Graphics, Core Text and Accelerate draw. The effect is Core Image with a kernel in Metal's language, compiled while this runs.
#include "common.h"
#import <Accelerate/Accelerate.h>
#import <CoreImage/CoreImage.h>
#import <CoreText/CoreText.h>
#import <Metal/Metal.h>

static CGContextRef c, g;
static CGImageRef pic;
static CGColorSpaceRef space;
static CTLineRef text[25];
static uint8_t *px, *dim, *tmp, *air, *to;
static int W, H, sw, sh;
static double K;
static CIContext *ci;
static CIWarpKernel *ripple;

static CGColorRef rgb(unsigned v, double a) {
    return (CGColorRef)CFAutorelease(CGColorCreate(space, (CGFloat[]){(v >> 16) / 255., (v >> 8 & 255) / 255., (v & 255) / 255., a}));
}
static CTLineRef lay(const char *s, double size, CFStringRef font, unsigned colour) {
    NSDictionary *how = @{(id)kCTFontAttributeName : CFBridgingRelease(CTFontCreateWithName(font, size, 0)), (id)kCTForegroundColorAttributeName : (__bridge id)rgb(colour, 1)};
    return CTLineCreateWithAttributedString((CFAttributedStringRef)[[NSAttributedString alloc] initWithString:@(s) attributes:how]);
}
static CGContextRef bitmap(void *p, int w, int h, double k) { // with y down, as the scene has it
    CGContextRef c = CGBitmapContextCreate(p, w, h, 8, w * 4, space, kCGImageAlphaPremultipliedLast);
    CGContextTranslateCTM(c, 0, h), CGContextScaleCTM(c, k, -k);
    CGContextSetTextMatrix(c, CGAffineTransformMakeScale(1, -1));
    return c;
}
void start(int w, int h, double k, uint8_t *out) {
    W = w, H = h, K = k, to = out, sw = w / 4, sh = h / 4;
    space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    px = malloc(w * h * 4), dim = malloc(sw * sh * 4), tmp = malloc(sw * sh * 4), air = malloc(w * h * 4);
    c = bitmap(px, w, h, k), g = bitmap(dim, sw, sh, k / 4);
    CGContextRef p = CGBitmapContextCreate(S.pic, S.n, S.n, 8, S.n * 4, space, kCGImageAlphaPremultipliedLast);
    pic = CGBitmapContextCreateImage(p);
    for (int i = 0; i < 12; i++) text[i] = lay(S.cards[i].title, 32, CFSTR("HelveticaNeue-Bold"), S.ink), text[i + 12] = lay(S.cards[i].body, 20, CFSTR("HelveticaNeue"), 0x9d8fbd);
    text[24] = lay(S.line, S.ls, CFSTR("HelveticaNeue"), S.ink);
}
static void card(CGContextRef c, Card a) {
    CGPathRef p = CGPathCreateWithRoundedRect(CGRectMake(a.x, a.y, a.w, a.h), a.r, a.r, 0);
    CGContextAddPath(c, p), CGPathRelease(p);
}
static void links(CGContextRef c) {
    for (int i = 0; i < 14; i++) { double *l = S.links[i]; CGContextMoveToPoint(c, l[0], l[1]), CGContextAddCurveToPoint(c, l[2], l[3], l[4], l[5], l[6], l[7]); }
}
static CGGradientRef shades(int n, unsigned *v) {
    CGFloat at[32];
    CFMutableArrayRef a = CFArrayCreateMutable(0, n, &kCFTypeArrayCallBacks);
    for (int i = 0; i < n; i++) CFArrayAppendValue(a, rgb(v[i], 1)), at[i] = i / (n - 1.);
    CGGradientRef s = CGGradientCreateWithColors(space, a, at);
    CFRelease(a);
    return s;
}
/// The path of the context as a line in the colours of neon. A gradient can neither repeat nor be a pen here, so it is long and the line is a clip.
static void neon(CGContextRef c, double width, double t) {
    unsigned v[31];
    for (int i = 0; i < 31; i++) v[i] = (unsigned[]){0x00b0ff, 0xff5e87, 0xa870ff}[i % 3];
    CGGradientRef s = shades(31, v);
    double d = -fmod(t * 45, 450);
    CGContextSaveGState(c);
    CGContextSetLineWidth(c, width), CGContextReplacePathWithStrokedPath(c), CGContextClip(c);
    CGContextDrawLinearGradient(c, s, CGPointMake(d, d), CGPointMake(d + 4500, d + 4500), 0);
    CGContextRestoreGState(c), CGGradientRelease(s);
}
static void words(CTLineRef l, double x, double y) { CGContextSetTextPosition(c, x, y), CTLineDraw(l, c); }

static void bend(double t) {
    if (!ci) {
        ci = [CIContext contextWithMTLDevice:MTLCreateSystemDefaultDevice() options:@{kCIContextWorkingColorSpace : NSNull.null, kCIContextCacheIntermediates : @NO}];
        NSError *e = nil;
        ripple = (CIWarpKernel *)[CIKernel kernelsWithMetalString:@"#include <CoreImage/CoreImage.h>\n"
            "[[stitchable]] float2 ripple(float x, float y, float k, float t, coreimage::destination at) {"
            " float2 d = at.coord() - float2(x, y); float r = length(d) / k;"
            " return at.coord() + d / max(r * k, 1.0) * k * 14 * sin(r / 22 - t * 6) * exp(-r / 500); }" error:&e].firstObject;
        if (!ripple) NSLog(@"no kernel: %@", e), exit(1);
    }
    CGRect all = CGRectMake(0, 0, W, H);
    CIImage *i = [CIImage imageWithBitmapData:[NSData dataWithBytesNoCopy:px length:W * H * 4 freeWhenDone:NO] bytesPerRow:W * 4 size:all.size format:kCIFormatRGBA8 colorSpace:nil];
    i = [ripple applyWithExtent:all roiCallback:^(int n, CGRect r) { return CGRectInset(r, -20, -20); } inputImage:i.imageByClampingToExtent arguments:@[ @(W / 2.), @(H / 2.), @(K), @(t) ]];
    i = [i imageByApplyingFilter:@"CIBloom" withInputParameters:@{@"inputRadius" : @(16 * K), @"inputIntensity" : @.6}];
    [ci render:i toBitmap:to rowBytes:W * 4 bounds:all format:kCIFormatRGBA8 colorSpace:nil];
}
void frame(double t, int effect) {
    CGContextSetFillColorWithColor(c, rgb(S.ground, 1)), CGContextFillRect(c, CGRectMake(0, 0, S.w, S.h));
    CGContextClearRect(g, CGRectMake(0, 0, S.w, S.h));
    links(g);
    for (int i = 0; i < 12; i++) card(g, S.cards[i]);
    neon(g, 12, t);
    vImage_Buffer a = {dim, sh, sw, sw * 4}, b = {tmp, sh, sw, sw * 4};
    int r = 2 * (int)(6 * K + .5) + 1;
    vImageTentConvolve_ARGB8888(&a, &b, 0, 0, 0, r, r, 0, kvImageEdgeExtend | kvImageDoNotTile);
    // CGContextDrawImage takes 35 ms to make this small picture large, at any quality, so Accelerate does it and one loop adds it.
    vImage_Buffer big = {air, H, W, W * 4};
    vImageScale_ARGB8888(&b, &big, 0, kvImageNoFlags);
    for (int i = 0; i < W * H * 4; i++) { int v = px[i] + air[i]; px[i] = v > 255 ? 255 : v; }
    links(c), neon(c, 4, t);
    for (int i = 0; i < 200; i++) {
        Dot o = S.dots[i];
        CGContextSetFillColorWithColor(c, rgb(o.c, o.a));
        CGContextFillEllipseInRect(c, CGRectMake(o.x + 6 * sin(t * 2 + i) - o.r, o.y - o.r, 2 * o.r, 2 * o.r));
    }
    CGContextAddLines(c, (CGPoint *)S.path, 500), CGContextClosePath(c);
    CGPathRef p = CGContextCopyPath(c);
    CGContextSetFillColorWithColor(c, rgb(S.fill, S.alpha)), CGContextFillPath(c);
    CGContextSetStrokeColorWithColor(c, rgb(S.stroke, 1)), CGContextSetLineWidth(c, S.width), CGContextSetLineDash(c, 0, S.dash, 2);
    CGContextAddPath(c, p), CGContextStrokePath(c), CGContextSetLineDash(c, 0, 0, 0), CGPathRelease(p);
    CGContextSaveGState(c);
    CGContextTranslateCTM(c, S.px, S.py), CGContextRotateCTM(c, S.pt), CGContextScaleCTM(c, S.ps, -S.ps);
    CGContextDrawImage(c, CGRectMake(-S.n / 2, -S.n / 2, S.n, S.n), pic), CGContextRestoreGState(c);
    for (int i = 0; i < 12; i++) {
        Card a = S.cards[i];
        CGGradientRef s = shades(2, (unsigned[]){a.top, a.bottom});
        CGContextSaveGState(c), card(c, a), CGContextClip(c);
        CGContextDrawLinearGradient(c, s, CGPointMake(0, a.y), CGPointMake(0, a.y + a.h), 0), CGContextRestoreGState(c), CGGradientRelease(s);
        card(c, a), neon(c, 3, t);
        words(text[i], a.x + 30, a.y + 70), words(text[i + 12], a.x + 30, a.y + 120);
    }
    words(text[24], S.lx, S.ly);
    if (effect) bend(t); else memcpy(to, px, W * H * 4);
}
