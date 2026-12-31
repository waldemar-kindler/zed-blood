;;; ABOUTME: Scopes in which quotes do not close themselves.
;;; ABOUTME: Used by `not_in` in config.toml.
[
  (string)
  (raw_string)
  (block_string)
  (bytes_string)
  (c_string)
  (char)
] @string

[
  (line_comment)
  (doc_comment)
] @comment.inclusive
