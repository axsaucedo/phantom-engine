// WebKit draws page.html in a view that is in no window. The page hands every frame over as the body of a request to a scheme of ours.
// Nothing shows: the program may have no icon in the Dock and no focus. It loads nothing but the two files beside it.
#define OWN_MAIN
#include "common.h"
#import <AppKit/AppKit.h>
#include <libproc.h>
#include <mach/mach_time.h>
#import <WebKit/WebKit.h>

static uint8_t *out;
static int W, H, frames, seen, snap;
static double at, ms[1000], c0;
static WKWebView *view;

static void used(double *cpu, double *mb) { // of this process and the three that WebKit starts
    *cpu = *mb = 0;
    int pids[4] = {getpid()}, n = 1;
    for (NSString *k in @[ @"_webProcessIdentifier", @"_gpuProcessIdentifier", @"_networkProcessIdentifier" ])
        @try { pids[n++] = [[(id)view valueForKey:k] intValue]; } @catch (id e) { n--; }
    mach_timebase_info_data_t tb;
    mach_timebase_info(&tb);
    for (int i = 0; i < n; i++) {
        struct rusage_info_v4 r;
        if (pids[i] && !proc_pid_rusage(pids[i], RUSAGE_INFO_V4, (void *)&r))
            *cpu += (r.ri_user_time + r.ri_system_time) * (double)tb.numer / tb.denom / 1e6, *mb += r.ri_lifetime_max_phys_footprint / 1e6;
    }
}
static void done(void) {
    double c, mb;
    used(&c, &mb);
    qsort(ms, frames, 8, up);
    printf("{\"ms\":%.2f,\"p95\":%.2f,\"cpu\":%.2f,\"mb\":%.0f}\n", ms[frames / 2], ms[frames * 95 / 100], (c - c0) / (frames ?: 1), mb);
    exit(0);
}

@interface Files : NSObject <WKURLSchemeHandler>
@end
@implementation Files
- (void)webView:(WKWebView *)v startURLSchemeTask:(id<WKURLSchemeTask>)task {
    NSURLRequest *q = task.request;
    NSData *d = NSData.data;
    if ([q.HTTPMethod isEqual:@"POST"]) {
        d = q.HTTPBody;
        if (d.length != W * H * 4) printf("%s\n", [[[NSString alloc] initWithData:d encoding:4] UTF8String]), exit(1);
        memcpy(out, d.bytes, d.length), d = NSData.data;
        double t = now(), mb;
        int i = seen++ - 20;
        if (i >= 0) ms[i] = t - at;
        if (i == -1) used(&c0, &mb);
        at = t;
        if (!frames || i == frames - 1) done();
    } else d = [NSData dataWithContentsOfFile:[[@(__FILE__) stringByDeletingLastPathComponent] stringByAppendingPathComponent:q.URL.lastPathComponent]];
    [task didReceiveResponse:[[NSHTTPURLResponse alloc] initWithURL:q.URL statusCode:200 HTTPVersion:@"HTTP/1.1"
                                                       headerFields:@{@"Content-Type" : [q.URL.pathExtension isEqual:@"html"] ? @"text/html; charset=utf-8" : @"application/json"}]];
    [task didReceiveData:d];
    [task didFinish];
}
- (void)webView:(WKWebView *)v stopURLSchemeTask:(id)t {}
@end

/// The other way to get pixels: ask the view for a picture of itself.
static void shot(void) {
    [view takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *i, NSError *e) {
        double t = now();
        if (!i) printf("no snapshot: %s\n", e.description.UTF8String), exit(1);
        CGImageRef g = [i CGImageForProposedRect:0 context:0 hints:0];
        CGContextRef c = CGBitmapContextCreate(out, W, H, 8, W * 4, CGImageGetColorSpace(g), (CGBitmapInfo)kCGImageAlphaPremultipliedLast);
        CGContextDrawImage(c, CGRectMake(0, 0, W, H), g), CGContextRelease(c);
        if (seen) ms[seen - 1] = t - at;
        at = t;
        if (seen++ == frames) done();
        shot();
    }];
}

int main(int argc, char **argv) {
    double k = atof(argv[1]);
    frames = atoi(argv[3]), W = 2352 * k, H = 1518 * k, snap = argc > 5;
    int fd = open(argv[4], O_RDWR | O_CREAT, 0644);
    ftruncate(fd, (off_t)W * H * 4);
    out = mmap(0, (size_t)W * H * 4, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    [NSApplication.sharedApplication setActivationPolicy:NSApplicationActivationPolicyProhibited];
    WKWebViewConfiguration *how = [WKWebViewConfiguration new];
    how.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    // Without these two, one run in two came down to about a frame a second, since nobody sees the page.
    how.preferences.inactiveSchedulingPolicy = WKInactiveSchedulingPolicyNone;
    id awake = [NSProcessInfo.processInfo beginActivityWithOptions:NSActivityUserInitiated | NSActivityLatencyCritical reason:@"frames"];
    (void)awake;
    Files *files = [Files new];
    [how setURLSchemeHandler:files forURLScheme:@"ours"];
    view = [[WKWebView alloc] initWithFrame:NSMakeRect(0, 0, W, H) configuration:how];
    [view loadRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:[NSString stringWithFormat:@"ours://here/page.html?k=%g&effect=%s&snap=%d", k, argv[2], snap]]]];
    if (snap) dispatch_after(dispatch_time(0, 1500 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ at = now(), shot(); });
    dispatch_after(dispatch_time(0, 60 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ printf("too slow: %d frames in 60 s\n", seen), exit(1); });
    [NSApp run];
}
