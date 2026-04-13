# Mermaid Diagrams Test

This document tests Mermaid diagram syntax support. Note: Mermaid support depends on the Markdown processor capabilities.

## 1. Flowcharts

### Simple Flowchart

```mermaid
flowchart TD
    Start([Start]) --> Input[/Input Data/]
    Input --> Process[Process Data]
    Process --> Decision{Valid?}
    Decision -->|Yes| Output[/Output Result/]
    Decision -->|No| Error[Log Error]
    Output --> End([End])
    Error --> End
```

### Complex Flowchart with Subgraphs

```mermaid
flowchart LR
    subgraph Frontend
        A[User Interface] --> B[React Components]
        B --> C[State Management]
    end

    subgraph Backend
        D[API Gateway] --> E[Business Logic]
        E --> F[Data Access Layer]
    end

    subgraph Database
        G[(PostgreSQL)]
        H[(Redis Cache)]
    end

    C --> D
    F --> G
    F --> H
```

---

## 2. Sequence Diagrams

### User Login Sequence

```mermaid
sequenceDiagram
    participant User
    participant Browser
    participant Server
    participant Database

    User->>Browser: Enter credentials
    Browser->>Server: POST /login
    Server->>Database: Query user
    Database-->>Server: Return user data
    Server->>Server: Verify password
    alt Credentials valid
        Server-->>Browser: Return JWT token
        Browser-->>User: Show dashboard
    else Credentials invalid
        Server-->>Browser: Return 401 error
        Browser-->>User: Show error message
    end
```

### API Request Flow

```mermaid
sequenceDiagram
    autonumber
    Client->>+API: GET /users/123
    API->>+Cache: Check cache
    Cache-->>-API: Cache miss
    API->>+Database: SELECT * FROM users WHERE id=123
    Database-->>-API: User data
    API->>+Cache: Store in cache
    Cache-->>-API: OK
    API-->>-Client: 200 OK + User JSON
```

---

## 3. Class Diagrams

### Basic Class Diagram

```mermaid
classDiagram
    class Animal {
        +String name
        +int age
        +makeSound()
        +eat()
    }

    class Dog {
        +String breed
        +bark()
        +fetch()
    }

    class Cat {
        +String color
        +meow()
        +scratch()
    }

    Animal <|-- Dog
    Animal <|-- Cat
```

### Complex Class Relationships

```mermaid
classDiagram
    class User {
        +int id
        +string email
        +string password
        +register()
        +login()
        +logout()
    }

    class Post {
        +int id
        +string title
        +string content
        +DateTime createdAt
        +publish()
        +delete()
    }

    class Comment {
        +int id
        +string text
        +DateTime createdAt
        +edit()
        +delete()
    }

    class Tag {
        +int id
        +string name
    }

    User "1" --> "*" Post : creates
    User "1" --> "*" Comment : writes
    Post "1" --> "*" Comment : has
    Post "*" --> "*" Tag : tagged with
```

---

## 4. State Diagrams

### Order State Machine

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Processing : Payment confirmed
    Pending --> Cancelled : User cancels
    Processing --> Shipped : Items packed
    Processing --> Cancelled : Out of stock
    Shipped --> Delivered : Received
    Delivered --> [*]
    Cancelled --> [*]
```

### Connection States

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Connecting : connect()
    Connecting --> Connected : success
    Connecting --> Disconnected : timeout
    Connected --> Disconnected : disconnect()
    Connected --> Reconnecting : connection lost
    Reconnecting --> Connected : reconnected
    Reconnecting --> Disconnected : max retries
```

---

## 5. Entity Relationship Diagrams

### Database Schema

```mermaid
erDiagram
    USER ||--o{ POST : creates
    USER ||--o{ COMMENT : writes
    POST ||--o{ COMMENT : has
    POST }o--o{ TAG : tagged

    USER {
        int id PK
        string email UK
        string password
        datetime created_at
    }

    POST {
        int id PK
        int user_id FK
        string title
        text content
        datetime created_at
    }

    COMMENT {
        int id PK
        int user_id FK
        int post_id FK
        text content
        datetime created_at
    }

    TAG {
        int id PK
        string name UK
    }
```

---

## 6. Gantt Charts

### Project Timeline

```mermaid
gantt
    title Project Development Timeline
    dateFormat YYYY-MM-DD

    section Planning
    Requirements gathering    :done, req, 2024-01-01, 2024-01-14
    Design phase             :done, design, 2024-01-15, 2024-01-28

    section Development
    Backend development      :active, backend, 2024-01-29, 2024-03-15
    Frontend development     :frontend, 2024-02-15, 2024-03-30
    Database setup          :done, db, 2024-01-29, 2024-02-05

    section Testing
    Unit testing            :testing, 2024-03-16, 2024-03-30
    Integration testing     :2024-03-31, 2024-04-14

    section Deployment
    Staging deployment      :2024-04-15, 2024-04-21
    Production deployment   :milestone, 2024-04-22, 0d
```

---

## 7. Pie Charts

### Market Share

```mermaid
pie title Browser Market Share
    "Chrome" : 65
    "Safari" : 18
    "Firefox" : 8
    "Edge" : 5
    "Others" : 4
```

### Budget Allocation

```mermaid
pie title Annual Budget Distribution
    "Development" : 40
    "Marketing" : 25
    "Operations" : 20
    "Research" : 10
    "Admin" : 5
```

---

## 8. Git Graph

### Branch Strategy

```mermaid
gitGraph
    commit id: "Initial commit"
    commit id: "Add README"
    branch develop
    checkout develop
    commit id: "Setup project"
    branch feature-login
    checkout feature-login
    commit id: "Add login form"
    commit id: "Add validation"
    checkout develop
    merge feature-login
    checkout main
    merge develop tag: "v1.0"
    checkout develop
    commit id: "Bug fixes"
    checkout main
    merge develop tag: "v1.1"
```

---

## 9. User Journey

```mermaid
journey
    title User Shopping Journey
    section Browse
      Visit website: 5: User
      Search products: 4: User
      View details: 5: User
    section Purchase
      Add to cart: 4: User
      Enter shipping: 3: User
      Payment: 2: User, System
    section Post-purchase
      Order confirmation: 5: User, System
      Track shipping: 4: User
      Receive product: 5: User
```

---

## 10. Requirement Diagram

```mermaid
requirementDiagram
    requirement user_authentication {
        id: 1
        text: Users must be able to login
        risk: high
        verifymethod: test
    }

    requirement secure_password {
        id: 2
        text: Passwords must be encrypted
        risk: high
        verifymethod: inspection
    }

    requirement session_management {
        id: 3
        text: Sessions must timeout after 30 minutes
        risk: medium
        verifymethod: test
    }

    element login_form {
        type: interface
    }

    element auth_service {
        type: service
    }

    login_form - satisfies -> user_authentication
    auth_service - satisfies -> secure_password
    auth_service - satisfies -> session_management
```

---

## 11. Mindmap

```mermaid
mindmap
  root((Web Application))
    Frontend
      React
      Vue
      Angular
    Backend
      Node.js
        Express
        Fastify
      Python
        Django
        Flask
      Go
    Database
      SQL
        PostgreSQL
        MySQL
      NoSQL
        MongoDB
        Redis
    DevOps
      CI/CD
      Docker
      Kubernetes
```

---

## 12. Timeline

```mermaid
timeline
    title Company Milestones
    2020 : Founded
         : First product
    2021 : Series A funding
         : 50 employees
    2022 : Product launch
         : 100k users
    2023 : Series B funding
         : International expansion
    2024 : 1M users
         : Profitable
```

---

## 13. Quadrant Chart

```mermaid
quadrantChart
    title Tech Adoption Assessment
    x-axis Low Adoption --> High Adoption
    y-axis Low Impact --> High Impact
    quadrant-1 Invest
    quadrant-2 Explore
    quadrant-3 Avoid
    quadrant-4 Monitor

    Kubernetes: [0.8, 0.9]
    Docker: [0.9, 0.8]
    Microservices: [0.6, 0.7]
    Serverless: [0.4, 0.6]
    GraphQL: [0.5, 0.5]
    REST API: [0.95, 0.7]
    MongoDB: [0.7, 0.6]
    PostgreSQL: [0.85, 0.8]
```

---

## 14. Architecture Diagrams

### C4 Context Diagram

```mermaid
C4Context
    title System Context Diagram for E-commerce Platform

    Person(customer, "Customer", "A user who purchases products")
    Person(admin, "Admin", "Manages the system")

    System(ecommerce, "E-commerce Platform", "Allows customers to buy products online")

    System_Ext(payment, "Payment Gateway", "Processes payments")
    System_Ext(shipping, "Shipping Service", "Handles deliveries")
    System_Ext(email, "Email Service", "Sends notifications")

    Rel(customer, ecommerce, "Uses", "HTTPS")
    Rel(admin, ecommerce, "Manages", "HTTPS")
    Rel(ecommerce, payment, "Processes payments via", "HTTPS")
    Rel(ecommerce, shipping, "Requests delivery via", "API")
    Rel(ecommerce, email, "Sends emails via", "SMTP")
```

---

## 15. Block Diagram

```mermaid
block-beta
    columns 3

    Frontend space Backend
    space Database space

    Frontend --> Backend
    Backend --> Database

    block:cloud
        API["API Gateway"]
        Auth["Auth Service"]
        Business["Business Logic"]
    end

    Backend --> cloud
```

---

## 16. Sankey Diagram

```mermaid
%%{init: {'theme':'base'}}%%
sankey-beta

Traffic Sources,Direct,25000
Traffic Sources,Organic Search,40000
Traffic Sources,Social Media,15000
Traffic Sources,Paid Ads,20000

Direct,Homepage,20000
Direct,Product Pages,5000

Organic Search,Blog,15000
Organic Search,Product Pages,25000

Social Media,Homepage,10000
Social Media,Blog,5000

Paid Ads,Landing Pages,20000

Homepage,Signup,15000
Product Pages,Checkout,20000
Blog,Signup,10000
Landing Pages,Signup,15000

Signup,Purchase,35000
Checkout,Purchase,15000
```

---

## 17. XY Chart

```mermaid
xychart-beta
    title "Sales Revenue 2024"
    x-axis [Jan, Feb, Mar, Apr, May, Jun, Jul, Aug, Sep, Oct, Nov, Dec]
    y-axis "Revenue (thousands)" 0 --> 100
    line [20, 25, 30, 35, 45, 50, 55, 60, 65, 70, 75, 80]
    bar [15, 22, 28, 32, 40, 48, 52, 58, 62, 68, 72, 78]
```

---

## 18. Packet Diagram

```mermaid
packet-beta
0-15: Source Port
16-31: Destination Port
32-63: Sequence Number
64-95: Acknowledgment Number
96-99: Data Offset
100-105: Reserved
106: URG
107: ACK
108: PSH
109: RST
110: SYN
111: FIN
112-127: Window Size
128-143: Checksum
144-159: Urgent Pointer
160-191: Options
```

---

## Fallback: If Mermaid Not Supported

If Mermaid diagrams don't render, here are ASCII alternatives:

### Simple Flowchart (ASCII)
```
    ┌─────────┐
    │  Start  │
    └────┬────┘
         ↓
    ┌────────────┐
    │  Process   │
    └─────┬──────┘
          ↓
     ┌─────────┐
    ╱ Decision ╲
    ╲    ?    ╱
     └─┬───┬──┘
  Yes  │   │  No
       ↓   ↓
   ┌──────┬───────┐
   │ Act1 │  Act2 │
   └──┬───┴───┬───┘
      └───┬───┘
          ↓
     ┌─────────┐
     │   End   │
     └─────────┘
```

---

**End of Mermaid diagrams test.**

Note: Mermaid diagram support depends on the Markdown processor. If mdpdf doesn't support Mermaid, these will appear as code blocks. Consider using a Mermaid-to-image converter for full support.
