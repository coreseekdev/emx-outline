;; Markdown outline query
;; Captures headings and code blocks for outline view

;; H1 headings
(atx_heading
  (atx_h1_marker)
  (inline) @heading1)

;; H2 headings
(atx_heading
  (atx_h2_marker)
  (inline) @heading2)

;; H3 headings
(atx_heading
  (atx_h3_marker)
  (inline) @heading3)

;; H4 headings
(atx_heading
  (atx_h4_marker)
  (inline) @heading4)

;; H5 headings
(atx_heading
  (atx_h5_marker)
  (inline) @heading5)

;; H6 headings
(atx_heading
  (atx_h6_marker)
  (inline) @heading6)

;; Fenced code blocks
(fenced_code_block
  (code_fence_content) @code)

;; Indented code blocks
(indented_code_block) @code

;; Block quotes
(block_quote) @quote

;; Lists
(list) @list
