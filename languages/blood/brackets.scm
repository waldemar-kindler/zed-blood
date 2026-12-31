;;; ABOUTME: Pairs that Zed matches and colours.
;;; ABOUTME: Quotes match, but take no part in rainbow brackets.
("(" @open ")" @close)
("[" @open "]" @close)
("{" @open "}" @close)
(("\"" @open "\"" @close) (#set! rainbow.exclude))
