# Multi-Column Markdown Demo

## Option 1: Using Tables (Pure Markdown)

| Column 1 | Column 2 | Column 3 |
| -------- | -------- | -------- |
| Item A1  | Item B1  | Item C1  |
| Item A2  | Item B2  | Item C2  |
| Item A3  | Item B3  | Item C3  |

---

## Option 2: Using HTML (True Columns)

<div style="display: flex; gap: 20px;">

<div style="flex: 1; padding: 10px; border: 1px solid #ccc;">

### Column 1
- Apple  
- Banana  
- Cherry  

</div>

<div style="flex: 1; padding: 10px; border: 1px solid #ccc;">

### Column 2
- Dog  
- Cat  
- Rabbit  

</div>

<div style="flex: 1; padding: 10px; border: 1px solid #ccc;">

### Column 3
- Red  
- Green  
- Blue  

</div>

</div>

---

## Notes

- Tables work everywhere but are limited.
- HTML columns require renderer support (GitHub strips some styles).
- **Important:** blank lines are required after each opening `<div>` and before each `</div>` for the markdown parser to see the content inside.
