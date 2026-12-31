;;; ABOUTME: Text objects of Vim mode: functions and tests, types, and comments.
;;; ABOUTME: Implementations, services and layers count as types.
(fn_item body: (block "{" (_)* @function.inside "}")) @function.around
(fn_item !body) @function.around
(test_item body: (block "{" (_)* @function.inside "}")) @function.around

(struct_item "{" [(_) ","]* @class.inside "}") @class.around
(enum_item "{" [(_) ","]* @class.inside "}") @class.around
(trait_item "{" [(_) ","]* @class.inside "}") @class.around
(impl_item "{" [(_) ","]* @class.inside "}") @class.around
(service_item "{" [(_) ","]* @class.inside "}") @class.around
(layer_item) @class.around

[(line_comment) (doc_comment)]+ @comment.around
