package citeprocx

import (
	"errors"
	"fmt"
)

// Kinds of errors. Test for them with [errors.Is].
var (
	// ErrSyntax means that the input is not well-formed XML or JSON.
	ErrSyntax = errors.New("syntax")
	// ErrInvalid means that the input is well-formed, but wrong.
	ErrInvalid = errors.New("invalid")
	// ErrLimit means that the input exceeds one of the [Limits].
	ErrLimit = errors.New("limit")
	// ErrArgument means that the program made a mistake, such as an index
	// without a citation.
	ErrArgument = errors.New("argument")
	// ErrPending means that a text was read while the document had edits that no
	// call of [Document.Update] has rendered.
	ErrPending = errors.New("pending")
	// ErrInternal means that the module ran out of memory or has a bug. The
	// document cannot be used any more, but others can.
	ErrInternal = errors.New("internal")
)

// Error is the type of all errors of this package. Those of a file system for
// locales are passed on.
type Error struct {
	// Kind is one of the variables ErrSyntax, ErrInvalid, ErrLimit, ErrArgument,
	// ErrPending and ErrInternal.
	Kind    error
	Message string
	// Offset is the byte of the input at which the error is, or -1.
	Offset int
}

func (e *Error) Error() string {
	if e.Offset < 0 {
		return "citeprocx: " + e.Message
	}
	return fmt.Sprintf("citeprocx: %s (byte %d)", e.Message, e.Offset)
}

func (e *Error) Unwrap() error { return e.Kind }

func newError(kind error, format string, values ...any) error {
	return &Error{Kind: kind, Message: fmt.Sprintf(format, values...), Offset: -1}
}
