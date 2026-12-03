import QtQuick

// Soft silver "liquid metal" wallpaper in the spirit of M HUB's driver UI.
// Drawn with Canvas so it stays crisp at any window size without shipping a
// multi-megabyte video asset.
Item {
    id: root

    Canvas {
        id: canvas
        anchors.fill: parent
        renderTarget: Canvas.FramebufferObject

        onPaint: {
            const ctx = getContext("2d");
            const w = width;
            const h = height;
            if (w <= 0 || h <= 0)
                return;

            ctx.setTransform(1, 0, 0, 1, 0, 0);
            ctx.globalAlpha = 1;
            ctx.clearRect(0, 0, w, h);

            const base = ctx.createLinearGradient(0, 0, w, h);
            base.addColorStop(0, "#e1e4eb");
            base.addColorStop(0.42, "#d8dbe4");
            base.addColorStop(1, "#c5cad5");
            ctx.fillStyle = base;
            ctx.fillRect(0, 0, w, h);

            const glow = ctx.createRadialGradient(w * 0.26, h * 0.12, 0,
                                                  w * 0.26, h * 0.12,
                                                  Math.max(w, h) * 0.6);
            glow.addColorStop(0, "rgba(255,255,255,0.32)");
            glow.addColorStop(0.5, "rgba(255,255,255,0.08)");
            glow.addColorStop(1, "rgba(255,255,255,0)");
            ctx.fillStyle = glow;
            ctx.fillRect(0, 0, w, h);

            drawCapsule(ctx, w * 0.22, h * 0.28, w * 0.92, h * 1.0, -0.36,
                        "rgba(255,255,255,0.42)", "rgba(255,255,255,0.02)");
            drawCapsule(ctx, w * 0.92, h * 0.82, w * 0.88, h * 0.86, 0.48,
                        "rgba(255,255,255,0.24)", "rgba(255,255,255,0)");
            drawCapsule(ctx, w * 0.02, h * 0.96, w * 0.64, h * 0.54, 0.2,
                        "rgba(255,255,255,0.18)", "rgba(255,255,255,0)");
            drawCapsule(ctx, w * 0.74, h * 0.1, w * 0.46, h * 0.42, -0.2,
                        "rgba(178,188,206,0.18)", "rgba(178,188,206,0)");

            const shade = ctx.createLinearGradient(w * 0.68, 0, w, 0);
            shade.addColorStop(0, "rgba(28,32,44,0)");
            shade.addColorStop(1, "rgba(28,32,44,0.09)");
            ctx.fillStyle = shade;
            ctx.fillRect(0, 0, w, h);

            ctx.strokeStyle = "rgba(20,24,34,0.10)";
            ctx.lineWidth = 1;
            drawCross(ctx, w * 0.055, h * 0.76, 11);
            drawCross(ctx, w * 0.93, h * 0.2, 9);
            drawCross(ctx, w * 0.86, h * 0.93, 7);
        }

        function drawCapsule(ctx, cx, cy, cw, ch, angle, top, bottom) {
            ctx.save();
            ctx.translate(cx, cy);
            ctx.rotate(angle);
            roundedRect(ctx, -cw / 2, -ch / 2, cw, ch, Math.min(cw, ch) / 2);

            const fill = ctx.createLinearGradient(-cw / 2, -ch / 2, cw / 2, ch / 2);
            fill.addColorStop(0, top);
            fill.addColorStop(1, bottom);
            ctx.fillStyle = fill;
            ctx.fill();

            ctx.strokeStyle = "rgba(255,255,255,0.5)";
            ctx.lineWidth = 1.4;
            ctx.stroke();
            ctx.restore();
        }

        function roundedRect(ctx, x, y, w, h, r) {
            ctx.beginPath();
            ctx.moveTo(x + r, y);
            ctx.lineTo(x + w - r, y);
            ctx.arcTo(x + w, y, x + w, y + r, r);
            ctx.lineTo(x + w, y + h - r);
            ctx.arcTo(x + w, y + h, x + w - r, y + h, r);
            ctx.lineTo(x + r, y + h);
            ctx.arcTo(x, y + h, x, y + h - r, r);
            ctx.lineTo(x, y + r);
            ctx.arcTo(x, y, x + r, y, r);
            ctx.closePath();
        }

        function drawCross(ctx, x, y, size) {
            ctx.beginPath();
            ctx.moveTo(x - size, y);
            ctx.lineTo(x + size, y);
            ctx.moveTo(x, y - size);
            ctx.lineTo(x, y + size);
            ctx.stroke();
        }

        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
        Component.onCompleted: requestPaint()
    }
}
