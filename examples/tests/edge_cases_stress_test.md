# Edge Cases and Stress Test

This document tests edge cases, unusual formatting, and stress scenarios.

## 1. Empty Elements

### Empty Headings
####

### Empty Lists
-
- Item
-

### Empty Code Blocks
```

```

```javascript

```

---

## 2. Extreme Nesting

### 20-Level List Nesting
- Level 1
  - Level 2
    - Level 3
      - Level 4
        - Level 5
          - Level 6
            - Level 7
              - Level 8
                - Level 9
                  - Level 10
                    - Level 11
                      - Level 12
                        - Level 13
                          - Level 14
                            - Level 15
                              - Level 16
                                - Level 17
                                  - Level 18
                                    - Level 19
                                      - Level 20: This is deeply nested!

### 10-Level Blockquote Nesting
> Level 1
> > Level 2
> > > Level 3
> > > > Level 4
> > > > > Level 5
> > > > > > Level 6
> > > > > > > Level 7
> > > > > > > > Level 8
> > > > > > > > > Level 9
> > > > > > > > > > Level 10: Maximum depth!

---

## 3. Consecutive Formatting

### No Spaces Between Formats
**Bold***Italic*~~Strike~~`Code`<u>Underline</u><mark>Mark</mark>

### Overlapping Formats
**Bold *and italic* still bold** normal

*Italic **and bold** still italic* normal

~~Strike **with bold** still strike~~ normal

---

## 4. Very Long Lines

### 1000+ Character Line
Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum. Sed ut perspiciatis unde omnis iste natus error sit voluptatem accusantium doloremque laudantium, totam rem aperiam, eaque ipsa quae ab illo inventore veritatis et quasi architecto beatae vitae dicta sunt explicabo. Nemo enim ipsam voluptatem quia voluptas sit aspernatur aut odit aut fugit, sed quia consequuntur magni dolores eos qui ratione voluptatem sequi nesciunt. Neque porro quisquam est, qui dolorem ipsum quia dolor sit amet, consectetur, adipisci velit, sed quia non numquam eius modi tempora incidunt ut labore et dolore magnam aliquam quaerat voluptatem.

### Very Long Word
pneumonoultramicroscopicsilicovolcanoconiosis_is_a_very_long_medical_term_that_refers_to_a_lung_disease_caused_by_inhaling_very_fine_silica_particles_specifically_from_a_volcano_this_word_is_often_cited_as_one_of_the_longest_words_in_the_English_language

### Very Long URL
https://www.example.com/this/is/a/very/long/url/path/that/keeps/going/and/going/and/going/with/many/segments/to/test/how/the/pdf/renderer/handles/extremely/long/urls/that/might/need/to/wrap/or/break/across/multiple/lines?parameter1=value1&parameter2=value2&parameter3=value3&parameter4=value4&parameter5=value5

---

## 5. Special Character Stress Test

### Unicode Test
Chinese: 你好世界 こんにちは世界 안녕하세요
Arabic: مرحبا بالعالم
Hebrew: שלום עולם
Russian: Привет мир
Greek: Γειά σου κόσμε
Thai: สวัสดีชาวโลก
Korean: 한글 테스트
Japanese: 日本語のテスト ひらがな カタカナ

### Emoji Overload
😀😃😄😁😆😅😂🤣☺️😊😇🙂🙃😉😌😍🥰😘😗😙😚😋😛😝😜🤪🤨🧐🤓😎🤩🥳😏😒😞😔😟😕🙁☹️😣😖😫😩🥺😢😭😤😠😡🤬🤯😳🥵🥶😱😨😰😥😓🤗🤔🤭🤫🤥😶😐😑😬🙄😯😦😧😮😲🥱😴🤤😪😵🤐🥴🤢🤮🤧😷🤒🤕🤑🤠

### Special Symbols
`~!@#$%^&*()_+-={}[]|\:;"'<>,.?/

### Math Symbols
∀∂∃∅∇∈∉∋∏∑−∓∔∕∖∗∘∙√∛∜∝∞∟∠∡∢∣∤∥∦∧∨∩∪∫∬∭∮∯∰∱∲∳∴∵∶∷∸∹∺∻∼∽∾∿≀≁≂≃≄≅≆≇≈≉≊≋≌≍≎≏≐≑≒≓≔≕≖≗≘≙≚≛≜≝≞≟≠≡≢≣≤≥

---

## 6. Malformed Syntax

### Unclosed Formatting
**Bold without closing

*Italic without closing

~~Strike without closing

`Code without closing

[Link without closing paren(url

![Image without closing paren(url

### Mixed Delimiters
**Bold with *italic delimiter

*Italic with **bold delimiter

### Multiple Consecutive Delimiters
*****Five stars*****

_____Five underscores_____

~~~~~Five tildes~~~~~

---

## 7. Code Block Edge Cases

### Code Block with Backticks Inside
```javascript
const template = `This is a template literal with backticks`;
const nested = `Outer ${`inner`} template`;
const escaped = `Use \` to escape backticks`;
```

### Code Block with Triple Backticks
```
This code block contains ```
triple backticks inside
```
Should handle this gracefully
```

### Very Long Code Line
```javascript
const extremelyLongVariableNameThatGoesOnForeverAndEverWithoutAnyBreakingPointsOrSpacesJustToTestHowTheRendererHandlesThisKindOfSituationWhichMightOccurInRealWorldCode = "This is a very long string literal that also goes on for a very long time without any breaks or spaces just to make things even more difficult for the PDF renderer to handle properly";
```

---

## 8. Table Edge Cases

### Single Column Table
| Only One Column |
|-----------------|
| Row 1 |
| Row 2 |
| Row 3 |

### Single Row Table
| Col1 | Col2 | Col3 | Col4 |
|------|------|------|------|

### Empty Cells
|   |   |   |
|---|---|---|
|   |   |   |
|   |   |   |

### Table with Very Long Content in Cell
| Column | Content |
|--------|---------|
| Short | Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. This sentence just keeps going and going without any regard for cell boundaries or reasonable content length. |

### Misaligned Table
| A | B | C |
|---|---
| 1 | 2 | 3 |
|---|---|---|--|
| 4 | 5 |

---

## 9. Link Edge Cases

### Link with Special Characters
[Link with "quotes"](https://example.com)
[Link with 'apostrophes'](https://example.com)
[Link with (parens)](https://example.com)

### Link with No Text
[](https://example.com)

### Link to Anchor that Doesn't Exist
[Broken anchor](#this-anchor-does-not-exist)

### Link with Long Text
[This is a very long link text that goes on and on and on to test how the PDF renderer handles extremely long link text that might need to wrap across multiple lines or be truncated or handled in some other way](https://example.com)

---

## 10. Image Edge Cases

### Image with No Alt Text
![](https://picsum.photos/100/100?random=16)

### Image with Very Long Alt Text
![This is an extremely long alt text that describes the image in excruciating detail going on and on about every minute aspect of the image which is actually just a simple placeholder but we're pretending it needs this incredibly verbose description for some reason](https://picsum.photos/100/100?random=17)

### Broken Image URL
![Broken](https://this-url-does-not-exist.invalid/image.png)

---

## 11. HTML Edge Cases

### Unclosed HTML Tags
<div>This div is never closed

<strong>This strong is never closed

### Overlapping Tags
<strong><em>Bold and italic</strong></em>

### Self-Closing Tags
<br/>
<hr/>
<img src="test.png" />

### HTML Comments
<!-- This is a comment -->
Text after comment
<!-- Multi-line
comment that
spans several lines -->

---

## 12. Mixed Content Chaos

**Bold with *italic and <u>underline and `code` and ~~strike~~</u> all* together**

| Table | With | **Bold** | *Italic* | `Code` | ~~Strike~~ | [Link](url) |
|-------|------|----------|----------|--------|------------|-------------|
| And   | More | <u>Under</u> | <mark>Mark</mark> | H<sub>2</sub>O | E=mc<sup>2</sup> | 😀 |

> Blockquote with **bold** *italic* `code` ~~strike~~ <u>underline</u> [link](url) and ![image](img.png)
>
> | Even | A | Table |
> |------|---|-------|
> | In | Block | Quote |

1. List item with **bold** *italic* `code`

   > Nested blockquote in list
   >
   > ```javascript
   > // Code in blockquote in list
   > const x = 42;
   > ```

   | Table | In | List |
   |-------|----|----- |
   | With | Some | Data |

---

## 13. Whitespace Variations

### Multiple Spaces
This    has    multiple    spaces    between    words

### Tabs and Spaces
This	has	tabs	between	words

### Many Blank Lines












(Ten blank lines above)

### Mixed Line Endings
Line with Windows ending\r\n
Line with Unix ending\n
Line with old Mac ending\r

---

## 14. Paragraph Variations

Paragraph with
two trailing spaces for hard break.

Paragraph with\
backslash for hard break.

Paragraph with <br> HTML break tag.

Paragraph with <br/> self-closing break.

---

## 15. Definition List Edge Cases

Term without definition
:

: Definition without term

Multiple terms
Multiple terms again
: Single definition

Single term
: Multiple definitions
: More definitions
: Even more definitions

---

## 16. Task List Edge Cases

- [ ] Normal unchecked
- [x] Normal checked
- [X] Capital X checked
- [ x] Space before x
- [x ] Space after x
- [] Empty brackets
- [y] Wrong character
- [ ][ ] Double brackets

---

## 17. Reference Links

This is a [reference link][ref1].

This is another [reference link][ref2].

This reference [doesn't exist][missing].

[ref1]: https://example.com "Title 1"
[ref2]: https://example.com 'Title with single quotes'

---

## 18. Strikethrough Edge Cases

~~Simple strike~~

~~Strike with **bold**~~

~~Strike with *italic*~~

~~Strike with `code`~~

~~Strike
over
multiple
lines~~

---

## 19. Footnotes (if supported)

Here's a sentence with a footnote[^1].

Here's another one[^2].

[^1]: This is the first footnote.
[^2]: This is the second footnote with **bold** and *italic*.

---

## 20. Stress Test - Large Content

### 100 List Items

1. Item 1
2. Item 2
3. Item 3
4. Item 4
5. Item 5
6. Item 6
7. Item 7
8. Item 8
9. Item 9
10. Item 10
11. Item 11
12. Item 12
13. Item 13
14. Item 14
15. Item 15
16. Item 16
17. Item 17
18. Item 18
19. Item 19
20. Item 20
21. Item 21
22. Item 22
23. Item 23
24. Item 24
25. Item 25
26. Item 26
27. Item 27
28. Item 28
29. Item 29
30. Item 30
31. Item 31
32. Item 32
33. Item 33
34. Item 34
35. Item 35
36. Item 36
37. Item 37
38. Item 38
39. Item 39
40. Item 40
41. Item 41
42. Item 42
43. Item 43
44. Item 44
45. Item 45
46. Item 46
47. Item 47
48. Item 48
49. Item 49
50. Item 50
51. Item 51
52. Item 52
53. Item 53
54. Item 54
55. Item 55
56. Item 56
57. Item 57
58. Item 58
59. Item 59
60. Item 60
61. Item 61
62. Item 62
63. Item 63
64. Item 64
65. Item 65
66. Item 66
67. Item 67
68. Item 68
69. Item 69
70. Item 70
71. Item 71
72. Item 72
73. Item 73
74. Item 74
75. Item 75
76. Item 76
77. Item 77
78. Item 78
79. Item 79
80. Item 80
81. Item 81
82. Item 82
83. Item 83
84. Item 84
85. Item 85
86. Item 86
87. Item 87
88. Item 88
89. Item 89
90. Item 90
91. Item 91
92. Item 92
93. Item 93
94. Item 94
95. Item 95
96. Item 96
97. Item 97
98. Item 98
99. Item 99
100. Item 100

---

**End of edge cases and stress test.**

This document should push the limits of mdpdf's rendering capabilities and help identify any edge cases that need special handling.
