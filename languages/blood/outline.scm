;;; ABOUTME: Items in the outline and in breadcrumbs, each with its keyword.
;;; ABOUTME: Fields and variants are listed below their type.
(fn_item (visibility)? @context "fn" @context name: (_) @name) @item
(struct_item (visibility)? @context "struct" @context name: (_) @name) @item
(field (visibility)? @context name: (_) @name) @item
(enum_item (visibility)? @context "enum" @context name: (_) @name) @item
(variant name: (_) @name) @item
(trait_item (visibility)? @context "trait" @context name: (_) @name) @item
(impl_item "impl" @context trait: (_) @name "for" @context type: (_) @name) @item
(type_item (visibility)? @context "type" @context name: (_) @name) @item
(const_item (visibility)? @context "const" @context name: (_) @name) @item
(service_item (visibility)? @context "service" @context name: (_) @name) @item
(layer_item (visibility)? @context "layer" @context name: (_) @name) @item
(bundle_item (visibility)? @context "bundle" @context name: (_) @name) @item
(test_item ["test" "prop"] @context name: (_) @name) @item
