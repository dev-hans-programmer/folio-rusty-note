import AppKit
let out = CommandLine.arguments[1]
let s: CGFloat = 1024
let image = NSImage(size: NSSize(width:s,height:s))
image.lockFocus()
let bg = NSBezierPath(roundedRect:NSRect(x:40,y:40,width:944,height:944),xRadius:214,yRadius:214)
NSGradient(starting:NSColor(srgbRed:0.28,green:0.51,blue:0.39,alpha:1),ending:NSColor(srgbRed:0.13,green:0.32,blue:0.24,alpha:1))!.draw(in:bg,angle:270)
NSGraphicsContext.saveGraphicsState()
let shadow=NSShadow();shadow.shadowColor=NSColor.black.withAlphaComponent(0.2);shadow.shadowBlurRadius=25;shadow.shadowOffset=NSSize(width:0,height:-12);shadow.set()
NSColor(srgbRed:0.97,green:0.96,blue:0.89,alpha:1).setFill()
let page=NSBezierPath(roundedRect:NSRect(x:269,y:202,width:486,height:620),xRadius:35,yRadius:35);page.fill()
NSGraphicsContext.restoreGraphicsState()
NSColor(srgbRed:0.75,green:0.8,blue:0.67,alpha:1).setFill()
NSBezierPath(roundedRect:NSRect(x:293,y:202,width:12,height:620),xRadius:3,yRadius:3).fill()
NSColor(srgbRed:0.25,green:0.45,blue:0.34,alpha:1).setStroke()
for (i,width) in [300,300,220].enumerated() {let p=NSBezierPath();p.lineWidth=13;p.lineCapStyle = .round;p.move(to:NSPoint(x:359,y:440-i*66));p.line(to:NSPoint(x:359+width,y:440-i*66));p.stroke()}
let leaf=NSBezierPath();leaf.move(to:NSPoint(x:449,y:544));leaf.curve(to:NSPoint(x:628,y:718),controlPoint1:NSPoint(x:413,y:681),controlPoint2:NSPoint(x:546,y:736));leaf.curve(to:NSPoint(x:449,y:544),controlPoint1:NSPoint(x:658,y:579),controlPoint2:NSPoint(x:540,y:531));NSColor(srgbRed:0.33,green:0.54,blue:0.39,alpha:1).setFill();leaf.fill()
let stem=NSBezierPath();stem.lineWidth=7;stem.lineCapStyle = .round;stem.move(to:NSPoint(x:430,y:522));stem.curve(to:NSPoint(x:583,y:670),controlPoint1:NSPoint(x:486,y:583),controlPoint2:NSPoint(x:538,y:627));stem.stroke()
image.unlockFocus()
let bitmap=NSBitmapImageRep(data:image.tiffRepresentation!)!
try bitmap.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:out))
