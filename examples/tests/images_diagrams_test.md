# Images Test - Various Formats and Sources

This document tests different image formats, sources, and rendering scenarios.

## 1. Remote Images (HTTP/HTTPS)

### Standard Remote Images

![Small Image](https://picsum.photos/200/150)

![Medium Image](https://picsum.photos/400/300)

![Large Image](https://picsum.photos/800/400)

### Different Aspect Ratios

![Square](https://picsum.photos/300/300)

![Wide](https://picsum.photos/600/200)

![Tall](https://picsum.photos/200/600)

---

## 2. SVG Images (Inline)

### Simple SVG Circle

<svg width="200" height="200" xmlns="http://www.w3.org/2000/svg">
  <circle cx="100" cy="100" r="80" fill="#3498db" />
  <text x="100" y="110" font-size="20" fill="white" text-anchor="middle">SVG Circle</text>
</svg>

### SVG Rectangle with Gradient

<svg width="300" height="150" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="grad1" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" style="stop-color:rgb(52,152,219);stop-opacity:1" />
      <stop offset="100%" style="stop-color:rgb(231,76,60);stop-opacity:1" />
    </linearGradient>
  </defs>
  <rect width="300" height="150" fill="url(#grad1)" />
  <text x="150" y="80" font-size="24" fill="white" text-anchor="middle">Gradient</text>
</svg>

### SVG Path (Star)

<svg width="200" height="200" xmlns="http://www.w3.org/2000/svg">
  <path d="M100,20 L120,80 L180,80 L135,120 L155,180 L100,140 L45,180 L65,120 L20,80 L80,80 Z"
        fill="#f39c12" stroke="#e67e22" stroke-width="2"/>
</svg>

### SVG Chart

<svg width="400" height="200" xmlns="http://www.w3.org/2000/svg">
  <rect x="50" y="150" width="60" height="30" fill="#3498db"/>
  <rect x="120" y="100" width="60" height="80" fill="#e74c3c"/>
  <rect x="190" y="50" width="60" height="130" fill="#2ecc71"/>
  <rect x="260" y="80" width="60" height="100" fill="#f39c12"/>
  <text x="200" y="20" font-size="16" text-anchor="middle">Bar Chart</text>
  <line x1="40" y1="180" x2="330" y2="180" stroke="black" stroke-width="2"/>
  <line x1="40" y1="30" x2="40" y2="180" stroke="black" stroke-width="2"/>
</svg>

---

## 3. Data URL Images (Base64)

### Small PNG (Red Square)

![Red Square](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAoAAAAKCAYAAACNMs+9AAAAFUlEQVR42mP8z8BQz0AEYBxVSF+FABJADveWkH6oAAAAAElFTkSuQmCC)

### Small PNG (Blue Square)

![Blue Square](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAoAAAAKCAYAAACNMs+9AAAAFklEQVR42mNk+M9Qz0AEYBxVSF+FAAhKDveksOjmAAAAAElFTkSuQmCC)

### SVG as Data URL

![SVG Data URL](data:image/svg+xml;base64,PHN2ZyB3aWR0aD0iMTAwIiBoZWlnaHQ9IjEwMCIgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIj4KICA8Y2lyY2xlIGN4PSI1MCIgY3k9IjUwIiByPSI0MCIgZmlsbD0iIzllNTliNiIvPgogIDx0ZXh0IHg9IjUwIiB5PSI1NSIgZm9udC1zaXplPSIxNCIgZmlsbD0id2hpdGUiIHRleHQtYW5jaG9yPSJtaWRkbGUiPlNWRzwvdGV4dD4KPC9zdmc+)

---

## 4. Multiple Images in Sequence

![Image 1](https://picsum.photos/150/100?random=1)
![Image 2](https://picsum.photos/150/100?random=2)
![Image 3](https://picsum.photos/150/100?random=3)
![Image 4](https://picsum.photos/150/100?random=4)

---

## 5. Images in Different Contexts

### Image in List

1. First item
2. Second item with image:

   ![List Image](https://picsum.photos/200/150?random=5)

3. Third item

### Image in Blockquote

> Here's a blockquote with an image:
>
> ![Blockquote Image](https://picsum.photos/300/200?random=6)
>
> Caption text below image.

### Image in Table

| Description | Image |
|-------------|-------|
| Table Image | ![Table Image](https://picsum.photos/100/75?random=7) |

---

## 6. Images with Links

### Clickable Image

[![Clickable Image](https://picsum.photos/250/150?random=8)](https://example.com)

Click the image above to visit example.com.

---

## 7. ASCII Art / Text Diagrams

### Simple Box Diagram

```
┌─────────────────────────────────┐
│         Application             │
│  ┌─────────┐    ┌────────────┐ │
│  │Frontend │───→│  Backend   │ │
│  └─────────┘    └────────────┘ │
│                       ↓         │
│                  ┌─────────┐   │
│                  │Database │   │
│                  └─────────┘   │
└─────────────────────────────────┘
```

### Flow Diagram

```
Start
  ↓
┌─────────────┐
│  Process A  │
└──────┬──────┘
       ↓
   ┌───────┐
   │Decision?│
   └─┬───┬─┘
Yes ↓   ↓ No
┌──────┐ ┌──────┐
│ Act 1│ │ Act 2│
└───┬──┘ └──┬───┘
    ↓       ↓
  ┌───────────┐
  │    End    │
  └───────────┘
```

### Network Diagram

```
        Internet
            |
      ┌─────┴─────┐
      │  Firewall │
      └─────┬─────┘
            |
      ┌─────┴─────┐
      │  Router   │
      └─┬───┬───┬─┘
        |   |   |
    ┌───┘   |   └───┐
    |       |       |
┌───┴──┐ ┌─┴──┐ ┌──┴───┐
│ PC 1 │ │ PC2│ │ PC 3 │
└──────┘ └────┘ └──────┘
```

### Sequence Diagram

```
Client          Server         Database
  |               |               |
  |---Request---->|               |
  |               |---Query------>|
  |               |<--Results-----|
  |<--Response----|               |
  |               |               |
```

### Entity Relationship

```
┌─────────────┐         ┌─────────────┐
│    User     │         │    Post     │
├─────────────┤         ├─────────────┤
│ id          │         │ id          │
│ name        │1      * │ title       │
│ email       ├────────<│ content     │
│ created_at  │  owns   │ user_id     │
└─────────────┘         │ created_at  │
                        └─────────────┘
```

---

## 8. Tree Structure

```
project/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   └── utils/
│       ├── mod.rs
│       └── helpers.rs
├── tests/
│   ├── integration.rs
│   └── unit.rs
├── Cargo.toml
└── README.md
```

---

## 9. Process Flow

```
┌─────────────────────────────────────────────────────────┐
│                     CI/CD Pipeline                      │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  [Git Push] → [Build] → [Test] → [Deploy]             │
│                  │         │         │                  │
│                  ↓         ↓         ↓                  │
│              Success?  Success?  Success?              │
│                  │         │         │                  │
│                  No        No        No                 │
│                  ↓         ↓         ↓                  │
│              [Notify] [Notify] [Rollback]             │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

---

## 10. Architecture Diagram

```
                    ┌──────────────────┐
                    │   Load Balancer  │
                    └────────┬─────────┘
                             │
              ┌──────────────┼──────────────┐
              │              │              │
        ┌─────▼─────┐  ┌────▼──────┐  ┌───▼──────┐
        │ Server 1  │  │ Server 2  │  │ Server 3 │
        └─────┬─────┘  └─────┬─────┘  └────┬─────┘
              │              │              │
              └──────────────┼──────────────┘
                             │
                      ┌──────▼───────┐
                      │   Database   │
                      │   (Primary)  │
                      └──────┬───────┘
                             │
                      ┌──────▼───────┐
                      │   Database   │
                      │  (Replica)   │
                      └──────────────┘
```

---

## 11. State Machine

```
              ┌───────┐
        ┌────→│ Idle  │←────┐
        │     └───┬───┘     │
        │         │         │
    timeout    start      stop
        │         │         │
        │     ┌───▼───┐     │
        └─────│Running│─────┘
              └───┬───┘
                  │
               error
                  │
              ┌───▼───┐
              │ Error │
              └───────┘
```

---

## 12. Data Flow

```
Input Data
    ↓
┌────────────┐
│  Validate  │
└─────┬──────┘
      ↓
┌────────────┐
│  Process   │
└─────┬──────┘
      ↓
┌────────────┐
│ Transform  │
└─────┬──────┘
      ↓
┌────────────┐
│   Store    │
└─────┬──────┘
      ↓
Output Data
```

---

## 13. Timeline

```
2020        2021        2022        2023        2024
  |           |           |           |           |
  • v1.0      |           |           |           |
  |           • v2.0      |           |           |
  |           |           • v3.0      |           |
  |           |           |           • v4.0      |
  |           |           |           |           • v5.0
  ↓           ↓           ↓           ↓           ↓
Alpha       Beta      Stable      LTS       Current
```

---

## 14. Complex ASCII Art

### Server Rack

```
╔═══════════════════════════╗
║    ██████  SERVER 1       ║
║    ██  ██  192.168.1.10   ║
║    ██████  [●●●●●○○○]     ║
╠═══════════════════════════╣
║    ██████  SERVER 2       ║
║    ██  ██  192.168.1.11   ║
║    ██████  [●●●●○○○○]     ║
╠═══════════════════════════╣
║    ██████  SERVER 3       ║
║    ██  ██  192.168.1.12   ║
║    ██████  [●●●○○○○○]     ║
╚═══════════════════════════╝
```

### Dashboard

```
╔════════════════════════════════════════╗
║          System Dashboard              ║
╠════════════════════════════════════════╣
║  CPU:  [████████░░] 80%                ║
║  RAM:  [██████░░░░] 60%                ║
║  DISK: [███░░░░░░░] 30%                ║
║  NET:  [██████████] 100 Mbps           ║
╠════════════════════════════════════════╣
║  Status: ● Online                      ║
║  Uptime: 15 days, 3 hours              ║
╚════════════════════════════════════════╝
```

---

## 15. Graph/Chart (ASCII)

### Bar Chart

```
Sales by Quarter (in $1000s)
─────────────────────────────
Q1 ████████████████  80
Q2 ████████████████████  100
Q3 ████████████  60
Q4 ████████████████████████  120
   0    25   50   75  100  125
```

### Line Graph

```
Performance Over Time
100 |                    ●
 90 |                 ●
 80 |              ●
 70 |           ●
 60 |        ●
 50 |     ●
 40 |  ●
 30 | ●
    └────────────────────────
    Jan  Mar  May  Jul  Sep
```

---

## 16. Icons and Symbols

```
✓ Success    ✗ Error     ⚠ Warning    ℹ Info
☀ Sunny      ☁ Cloudy    ☂ Rain       ❄ Snow
♥ Heart      ★ Star      ☮ Peace      ☯ Yin Yang
⚡ Power      ⚙ Settings  ⚖ Balance    ⚛ Atom
```

---

## 17. Multiple Image Formats Side by Side

| Format | Remote | Data URL | SVG |
|--------|--------|----------|-----|
| Example | ![Remote](https://picsum.photos/80/80?random=9) | ![Data](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAoAAAAKCAYAAACNMs+9AAAAFUlEQVR42mP8z8BQz0AEYBxVSF+FABJADveWkH6oAAAAAElFTkSuQmCC) | <svg width="80" height="80"><rect width="80" height="80" fill="#3498db"/><text x="40" y="45" fill="white" font-size="14" text-anchor="middle">SVG</text></svg> |

---

**End of images test.**

Note: Some features like local file paths and certain image formats may not work depending on mdpdf's capabilities and security restrictions.
