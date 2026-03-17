;; OCaml outline query
;; Captures modules, types, functions for outline view

;; Module definitions
(module_definition
  (module_binding (module_name) @name)) @module

;; Module type definitions
(module_type_definition (module_type_name) @name) @signature

;; Type definitions
(type_definition
  (type_binding
    name: (type_constructor) @name)) @type

;; Function definitions (with parameters)
(value_definition
  (let_binding
    pattern: (value_name) @name
    (parameter))) @function

;; Function definitions (with fun/function body)
(value_definition
  (let_binding
    pattern: (value_name) @name
    body: [(fun_expression) (function_expression)])) @function

;; External declarations
(external (value_name) @name) @external

;; Class definitions
(class_definition
  (class_binding (class_name) @name)) @class

;; Method definitions
(method_definition (method_name) @name) @method

;; Value definitions (simple let bindings)
(value_definition
  (let_binding pattern: (value_name) @name)) @value
