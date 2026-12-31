;;; ABOUTME: Run buttons beside tests and `main`; tasks.json has the task of each tag.
;;; ABOUTME: Names go into a shell command, so those with escapes, `$` or backticks get no button.
((test_item
  name: (string . "\"" . (string_content) @run @name . "\"" .)) @_test
  (#not-match? @name "[`\\\\$]")
  (#set! tag blood-test))

(source_file
  (fn_item name: (identifier) @run) @_main
  (#eq? @run "main")
  (#set! tag blood-main))
