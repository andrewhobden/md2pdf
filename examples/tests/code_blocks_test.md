# Code Blocks and Syntax Highlighting Test

This document tests code block rendering with various programming languages and edge cases.

## 1. Popular Programming Languages

### JavaScript
```javascript
// Event handling and async/await
async function fetchUserData(userId) {
  try {
    const response = await fetch(`/api/users/${userId}`);
    const data = await response.json();
    return data;
  } catch (error) {
    console.error('Error fetching user:', error);
    throw error;
  }
}

// Arrow functions and destructuring
const processData = ({ name, age, ...rest }) => ({
  fullName: name.toUpperCase(),
  isAdult: age >= 18,
  metadata: rest
});
```

### Python
```python
# Decorators and generators
def timing_decorator(func):
    def wrapper(*args, **kwargs):
        import time
        start = time.time()
        result = func(*args, **kwargs)
        end = time.time()
        print(f"{func.__name__} took {end - start:.4f}s")
        return result
    return wrapper

@timing_decorator
def fibonacci_generator(n):
    """Generate Fibonacci sequence up to n terms."""
    a, b = 0, 1
    for _ in range(n):
        yield a
        a, b = b, a + b

# List comprehension and type hints
from typing import List, Dict
def process_numbers(nums: List[int]) -> Dict[str, int]:
    return {
        'sum': sum(nums),
        'max': max(nums),
        'min': min(nums),
        'avg': sum(nums) // len(nums)
    }
```

### Rust
```rust
// Structs, traits, and generics
use std::fmt::Display;

trait Drawable {
    fn draw(&self);
}

struct Circle {
    radius: f64,
}

impl Drawable for Circle {
    fn draw(&self) {
        println!("Drawing circle with radius: {}", self.radius);
    }
}

// Generic function with trait bounds
fn print_and_draw<T: Display + Drawable>(item: T) {
    println!("Item: {}", item);
    item.draw();
}

// Pattern matching and Result type
fn divide(a: f64, b: f64) -> Result<f64, String> {
    match b {
        0.0 => Err(String::from("Division by zero")),
        _ => Ok(a / b),
    }
}
```

### Go
```go
// Interfaces and goroutines
package main

import (
    "fmt"
    "sync"
    "time"
)

type Worker interface {
    Work() string
}

type Employee struct {
    Name string
    ID   int
}

func (e Employee) Work() string {
    return fmt.Sprintf("%s is working", e.Name)
}

func main() {
    var wg sync.WaitGroup
    workers := make(chan string, 5)

    for i := 0; i < 5; i++ {
        wg.Add(1)
        go func(id int) {
            defer wg.Done()
            time.Sleep(time.Second)
            workers <- fmt.Sprintf("Worker %d done", id)
        }(i)
    }

    go func() {
        wg.Wait()
        close(workers)
    }()

    for msg := range workers {
        fmt.Println(msg)
    }
}
```

### Java
```java
// Generics, streams, and lambdas
import java.util.*;
import java.util.stream.*;

public class DataProcessor<T extends Comparable<T>> {
    private List<T> data;

    public DataProcessor(List<T> data) {
        this.data = data;
    }

    public List<T> filterAndSort(Predicate<T> filter) {
        return data.stream()
            .filter(filter)
            .sorted()
            .collect(Collectors.toList());
    }

    public static void main(String[] args) {
        DataProcessor<Integer> processor =
            new DataProcessor<>(Arrays.asList(5, 2, 8, 1, 9));

        List<Integer> filtered = processor.filterAndSort(x -> x > 3);
        filtered.forEach(System.out::println);
    }
}
```

### C++
```cpp
// Templates and STL
#include <iostream>
#include <vector>
#include <algorithm>
#include <memory>

template<typename T>
class SmartContainer {
private:
    std::vector<std::unique_ptr<T>> items;

public:
    void add(T* item) {
        items.push_back(std::unique_ptr<T>(item));
    }

    void processAll(std::function<void(T&)> func) {
        for (auto& item : items) {
            func(*item);
        }
    }
};

int main() {
    SmartContainer<int> container;
    container.add(new int(42));
    container.add(new int(100));

    container.processAll([](int& val) {
        std::cout << "Value: " << val << std::endl;
    });

    return 0;
}
```

---

## 2. Web Technologies

### HTML
```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Sample Page</title>
    <link rel="stylesheet" href="styles.css">
</head>
<body>
    <header>
        <nav>
            <ul>
                <li><a href="#home">Home</a></li>
                <li><a href="#about">About</a></li>
            </ul>
        </nav>
    </header>
    <main>
        <h1>Welcome</h1>
        <p>This is a sample HTML document.</p>
    </main>
    <script src="script.js"></script>
</body>
</html>
```

### CSS
```css
/* Modern CSS with Grid and Flexbox */
:root {
    --primary-color: #3498db;
    --secondary-color: #2ecc71;
    --spacing: 1rem;
}

.container {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: var(--spacing);
    padding: var(--spacing);
}

.card {
    display: flex;
    flex-direction: column;
    background: linear-gradient(135deg, var(--primary-color), var(--secondary-color));
    border-radius: 8px;
    box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
    transition: transform 0.3s ease;
}

.card:hover {
    transform: translateY(-5px);
}

@media (max-width: 768px) {
    .container {
        grid-template-columns: 1fr;
    }
}
```

### SQL
```sql
-- Complex query with joins and subqueries
WITH monthly_sales AS (
    SELECT
        DATE_TRUNC('month', order_date) as month,
        SUM(total_amount) as total_sales,
        COUNT(*) as order_count
    FROM orders
    WHERE order_date >= '2023-01-01'
    GROUP BY DATE_TRUNC('month', order_date)
)
SELECT
    u.id,
    u.name,
    u.email,
    COUNT(o.id) as total_orders,
    SUM(o.total_amount) as lifetime_value,
    ms.total_sales as monthly_sales
FROM users u
LEFT JOIN orders o ON u.id = o.user_id
LEFT JOIN monthly_sales ms ON DATE_TRUNC('month', o.order_date) = ms.month
WHERE u.created_at >= '2022-01-01'
GROUP BY u.id, u.name, u.email, ms.total_sales
HAVING SUM(o.total_amount) > 1000
ORDER BY lifetime_value DESC
LIMIT 100;
```

---

## 3. Shell Scripts

### Bash
```bash
#!/bin/bash
# System backup script with error handling

set -euo pipefail

BACKUP_DIR="/var/backups"
DATE=$(date +%Y%m%d_%H%M%S)
LOG_FILE="${BACKUP_DIR}/backup_${DATE}.log"

log() {
    echo "[$(date +'%Y-%m-%d %H:%M:%S')] $*" | tee -a "$LOG_FILE"
}

error_exit() {
    log "ERROR: $1"
    exit 1
}

# Create backup directory
mkdir -p "$BACKUP_DIR" || error_exit "Failed to create backup directory"

# Backup databases
log "Starting database backup..."
for db in $(mysql -e "SHOW DATABASES;" | grep -v Database | grep -v _schema); do
    log "Backing up database: $db"
    mysqldump "$db" | gzip > "${BACKUP_DIR}/${db}_${DATE}.sql.gz" || \
        error_exit "Failed to backup database $db"
done

# Cleanup old backups (keep last 7 days)
find "$BACKUP_DIR" -name "*.sql.gz" -mtime +7 -delete

log "Backup completed successfully"
```

### PowerShell
```powershell
# PowerShell script for system monitoring
function Get-SystemInfo {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory=$false)]
        [string[]]$ComputerName = $env:COMPUTERNAME
    )

    foreach ($computer in $ComputerName) {
        try {
            $os = Get-WmiObject -Class Win32_OperatingSystem -ComputerName $computer
            $cpu = Get-WmiObject -Class Win32_Processor -ComputerName $computer
            $mem = Get-WmiObject -Class Win32_PhysicalMemory -ComputerName $computer

            [PSCustomObject]@{
                ComputerName = $computer
                OS = $os.Caption
                Version = $os.Version
                CPU = $cpu.Name
                Cores = $cpu.NumberOfCores
                RAM_GB = [math]::Round(($mem | Measure-Object Capacity -Sum).Sum / 1GB, 2)
            }
        }
        catch {
            Write-Error "Failed to get info from $computer : $_"
        }
    }
}

Get-SystemInfo -ComputerName "localhost" | Format-Table -AutoSize
```

---

## 4. Configuration Files

### YAML
```yaml
# Kubernetes deployment configuration
apiVersion: apps/v1
kind: Deployment
metadata:
  name: web-app
  labels:
    app: web
    tier: frontend
spec:
  replicas: 3
  selector:
    matchLabels:
      app: web
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
      - name: nginx
        image: nginx:1.21
        ports:
        - containerPort: 80
        env:
        - name: ENV
          value: "production"
        resources:
          limits:
            cpu: "1"
            memory: "512Mi"
          requests:
            cpu: "0.5"
            memory: "256Mi"
```

### JSON
```json
{
  "name": "my-project",
  "version": "1.0.0",
  "description": "A sample project",
  "main": "index.js",
  "scripts": {
    "start": "node index.js",
    "test": "jest",
    "build": "webpack --mode production",
    "dev": "webpack-dev-server --mode development"
  },
  "dependencies": {
    "express": "^4.18.0",
    "lodash": "^4.17.21"
  },
  "devDependencies": {
    "jest": "^29.0.0",
    "webpack": "^5.75.0"
  },
  "keywords": ["example", "demo"],
  "author": "Developer",
  "license": "MIT"
}
```

### TOML
```toml
# Cargo.toml example
[package]
name = "my-rust-project"
version = "0.1.0"
edition = "2021"
authors = ["Developer <dev@example.com>"]

[dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }
reqwest = "0.11"

[dev-dependencies]
mockito = "0.31"

[profile.release]
opt-level = 3
lto = true
```

---

## 5. Markup Languages

### Markdown (in code block)
```markdown
# Heading 1
## Heading 2

**Bold text** and *italic text*

- List item 1
- List item 2
  - Nested item

[Link](https://example.com)

![Image](image.png)

`inline code`
```

### LaTeX
```latex
\documentclass{article}
\usepackage{amsmath}

\begin{document}

\title{Mathematical Equations}
\author{Mathematician}
\maketitle

\section{Introduction}
The quadratic formula is:
\begin{equation}
x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
\end{equation}

Einstein's famous equation:
\begin{equation}
E = mc^2
\end{equation}

\end{document}
```

---

## 6. Code with Special Characters

### Regular Expressions
```regex
# Email validation
^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$

# URL validation
^(https?:\/\/)?([\da-z\.-]+)\.([a-z\.]{2,6})([\/\w \.-]*)*\/?$

# Phone number
^\+?1?\s*\(?([0-9]{3})\)?[-.\s]?([0-9]{3})[-.\s]?([0-9]{4})$
```

### Special Characters Test
```text
Backticks: ```
Quotes: " ' " ' « »
Brackets: [ ] { } ( ) < >
Symbols: @ # $ % ^ & * ~ ` | \ /
Math: + - = × ÷ ± ≠ ≤ ≥ ∞
Arrows: → ← ↑ ↓ ⇒ ⇐
```

---

## 7. Long Lines Test

```javascript
// Very long line that should wrap
const veryLongVariableName = "This is a very long string that contains a lot of text and should test how the PDF renderer handles extremely long lines of code that exceed the normal width of the page and might need to wrap or scroll horizontally depending on the implementation";

// Long function call
fetchDataFromMultipleEndpoints(['https://api.example.com/users', 'https://api.example.com/posts', 'https://api.example.com/comments', 'https://api.example.com/likes'])
    .then(results => processAllResults(results))
    .catch(error => handleErrorWithDetailedLoggingAndUserNotification(error));
```

---

## 8. Indented Code Block (no language)

    # This is an indented code block
    # No language specified
    def hello():
        print("Hello, World!")

    hello()

---

## 9. Inline Code Mixed with Text

Here's some `inline code` mixed with normal text. You can use `variables`, `function_names`, `file.txt`, `/path/to/file`, and even longer inline code like `const result = await fetch('https://api.example.com').then(r => r.json())` within paragraphs.

```
Plain code block without language
No syntax highlighting
Just monospace font
```

---

**End of code blocks test.**
