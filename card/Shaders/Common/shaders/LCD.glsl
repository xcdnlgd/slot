#if defined(VERTEX)

attribute vec4 VertexCoord;
attribute vec4 TexCoord;
uniform vec2 OutputSize;
uniform vec4 u_rect;
varying vec2 v_uv;

void main()
{
    v_uv = TexCoord.xy;
    vec2 p = (u_rect.xy + TexCoord.xy * u_rect.zw) / OutputSize;
    gl_Position = vec4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
}

#elif defined(FRAGMENT)

#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

uniform sampler2D Texture;
uniform vec2 TextureSize;
uniform vec2 OutputSize;
uniform vec4 u_uv;
uniform vec4 u_pic;
varying vec2 v_uv;

const vec3 lcd_centres = vec3(1.0 / 6.0, 0.5, 5.0 / 6.0);
const float lcd_stripe = 0.9;
const float lcd_gap_y = 0.35;

vec3 lcd_ramp(vec3 x)
{
    vec3 u = fract(x + 0.5) - 0.5;
    return u - 2.0 * u * abs(u);
}

void main()
{
    vec2 uv = u_uv.xy + v_uv * u_uv.zw;
    vec3 c = texture2D(Texture, uv).rgb;
    bool inside = all(greaterThanEqual(uv, u_pic.xy)) && all(lessThan(uv, u_pic.zw));
    if (inside) {
        vec2 hp = 0.5 * u_uv.zw * TextureSize / OutputSize;
        vec2 p = uv * TextureSize;
        vec2 b = floor(p + hp);
        vec2 l0 = min(p - hp, b) - b + 1.0;
        vec2 r0 = max(p - hp, b) - b;
        vec2 r1 = p + hp - b;
        vec3 gl0 = lcd_ramp(l0.x - lcd_centres);
        vec3 gr0 = lcd_ramp(r0.x - lcd_centres);
        vec3 gr1 = lcd_ramp(r1.x - lcd_centres);
        vec3 gy = lcd_ramp(vec3(l0.y, r0.y, r1.y) - 0.5);
        vec3 wl = vec3(1.0 - l0.x) + lcd_stripe * (lcd_ramp(-lcd_centres) - gl0);
        vec3 wr = vec3(r1.x - r0.x) + lcd_stripe * (gr1 - gr0);
        float wt = (1.0 - l0.y) - lcd_gap_y * gy.x;
        float wb = (r1.y - r0.y) + lcd_gap_y * (gy.z - gy.y);
        vec2 lo = u_pic.xy * TextureSize + 0.5;
        vec2 hi = u_pic.zw * TextureSize - 0.5;
        vec2 a0 = clamp(b - 0.5, lo, hi) / TextureSize;
        vec2 a1 = clamp(b + 0.5, lo, hi) / TextureSize;
        vec3 c00 = texture2D(Texture, a0).rgb;
        vec3 c10 = texture2D(Texture, vec2(a1.x, a0.y)).rgb;
        vec3 c01 = texture2D(Texture, vec2(a0.x, a1.y)).rgb;
        vec3 c11 = texture2D(Texture, a1).rgb;
        vec3 lit = (c00 * c00 * wl + c10 * c10 * wr) * wt
                 + (c01 * c01 * wl + c11 * c11 * wr) * wb;
        c = sqrt(clamp(lit / (4.0 * hp.x * hp.y), 0.0, 1.0));
    }
    FRAG_COLOR = vec4(c, 1.0);
}

#endif
