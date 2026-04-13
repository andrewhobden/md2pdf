# Mixed Language Document (混合语言文档)

## English and Chinese Mix

This document contains both English and 中文字符 in the same paragraph. The font fallback system should automatically use Libertinus Serif for English and Noto Sans CJK for Chinese characters.

**Bold works too:** This is **bold English** and **粗体中文** in the same line.

## Japanese (日本語)

こんにちは世界！これはテストドキュメントです。

ひらがな: あいうえお
カタカナ: アイウエオ
漢字: 日本語の漢字テスト文章

## Korean (한국어)

안녕하세요 세계! 이것은 테스트 문서입니다.

한글 테스트: 가나다라마바사아자차카타파하
**굵은 글씨 테스트**

## Traditional Chinese (繁體中文)

你好世界！這是一個測試文檔。

這個文檔用於測試繁體中文字符的渲染效果。包括**粗體字符**和正常字符。

## Code Blocks with CJK Comments

```python
# 这是中文注释
def hello_world():
    """日本語のdocstring"""
    print("Hello, 世界!")  # 한국어 주석

# Mixed language in code
中文变量 = "Chinese variable name"
日本語変数 = "Japanese variable name"
```

## Tables with Mixed Content

| Language | Greeting | Notes |
|----------|----------|-------|
| English | Hello | Latin script |
| 中文 | 你好 | Chinese characters |
| 日本語 | こんにちは | Japanese mixed scripts |
| 한국어 | 안녕하세요 | Korean Hangul |

## All CJK Scripts Together

- Chinese: 你好世界 (Simplified: 你好世界, Traditional: 你好世界)
- Japanese: こんにちは世界 (Mixed: 日本語)
- Korean: 안녕하세요 세상 (Hangul: 한국어)

## Common CJK Characters

常用字：的一是在不了有和人这中大为上个国我以要他时来
常用漢字：的一是在不了有和人這中大為上個國我以要他時來
常用漢字：的一是在不了有和人這中大為上個國我以要他時來
상용 한자: 的一是在不了有和人這中大為上個國我以要他時來
