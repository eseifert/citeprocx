# frozen_string_literal: true

require "ffi"

module Citeprocx
  # The functions of the C library, and what all of them need.
  module Library
    extend FFI::Library

    name = { "windows" => "citeprocx.dll", "darwin" => "libciteprocx.dylib" }
    ffi_lib File.join(__dir__, name.fetch(FFI::Platform::OS, "libciteprocx.so"))

    # Text is a pointer and a length. A string that is passed as a pointer stays
    # alive and at its place until the function returns.
    TEXT = %i[pointer size_t].freeze

    # The same functions with and without this option differ in what other threads
    # can do. During the slow ones, they go on.
    SLOW = { blocking: true }.freeze

    def self.function(name, arguments, result, **)
      attach_function(name, :"cpx_#{name}", arguments, result, **)
    end

    # A function that returns a status and has an error as its last argument. The
    # result does not get lost if the thread is interrupted, because this happens
    # after it.
    def self.fallible(name, arguments, slow: false)
      raw = :"raw_#{name}"
      attach_function(raw, :"cpx_#{name}", [*arguments, :pointer], :int32, **(slow ? SLOW : {}))
      call = lambda do |*values|
        error = FFI::MemoryPointer.new(:pointer)
        status = public_send(raw, *values, error)
        fail_with(status, error.read_pointer) unless status.zero?
      end
      if slow
        define_singleton_method(name) do |*values|
          Thread.handle_interrupt(Object => :never) { call.call(*values) }
        end
      else
        define_singleton_method(name, &call)
      end
    end

    function :abi_version, [], :uint32
    raise LoadError, "the library does not belong to this version of citeprocx" if abi_version != 1

    function :error_message, %i[pointer pointer], :pointer
    function :error_offset, %i[pointer pointer], :bool
    function :error_free, [:pointer], :void

    function :texts_count, [:pointer], :size_t
    function :texts_data, %i[pointer pointer], :pointer
    function :texts_offsets, [:pointer], :pointer
    function :texts_free, [:pointer], :void

    function :limits_new, [], :pointer
    fallible :limits_set, %i[pointer int32 size_t]
    function :limits_free, [:pointer], :void

    fallible :style_parse, [*TEXT, :pointer, :pointer], slow: true
    function :style_id, %i[pointer pointer], :pointer
    function :style_title, %i[pointer pointer], :pointer
    function :style_parent, %i[pointer pointer], :pointer
    function :style_default_locale, %i[pointer pointer], :pointer
    function :style_uses_notes, [:pointer], :bool
    function :style_has_bibliography, [:pointer], :bool
    function :style_hanging_indent, [:pointer], :bool
    function :style_entry_spacing, [:pointer], :uint32
    function :style_line_spacing, [:pointer], :uint32
    function :style_second_field_align, [:pointer], :int32
    fallible :style_locales, [:pointer, *TEXT, :pointer]
    fallible :style_warnings, %i[pointer pointer]
    fallible :style_modules, [:pointer, *TEXT, :pointer, :pointer], slow: true
    fallible :style_add_module, [:pointer, *TEXT, *TEXT, :pointer], slow: true
    function :style_copy, [:pointer], :pointer
    function :style_free, [:pointer], :void

    fallible :locale_parse, [*TEXT, :pointer, :pointer], slow: true
    function :locale_lang, %i[pointer pointer], :pointer
    function :locale_free, [:pointer], :void

    fallible :references_parse, [*TEXT, :pointer, :pointer], slow: true
    fallible :references_ids, %i[pointer pointer]
    function :references_free, [:pointer], :void

    function :citation_new, [:uint32], :pointer
    fallible :citation_add, [:pointer, *TEXT]
    fallible :citation_set, [:pointer, :int32, *TEXT]
    fallible :citation_set_authors, %i[pointer int32]
    function :citation_free, [:pointer], :void

    function :languages_new, [], :pointer
    fallible :languages_add, [:pointer, :int32, *TEXT]
    fallible :languages_set_main, %i[pointer int32 int32]
    fallible :languages_show, [:pointer, :int32, :int32, *TEXT, *TEXT]
    function :languages_free, [:pointer], :void

    fallible :document_new,
             [:pointer, *TEXT, :pointer, :size_t, :int32, :pointer, :pointer], slow: true
    fallible :document_set_style, [:pointer, :pointer, *TEXT, :pointer, :size_t], slow: true
    fallible :document_add_json, [:pointer, *TEXT], slow: true
    fallible :document_add_references, %i[pointer pointer], slow: true
    fallible :document_set_abbreviations, [:pointer, *TEXT], slow: true
    fallible :document_set_languages, %i[pointer pointer]
    fallible :document_set_links, %i[pointer bool]
    fallible :document_remove_reference, [:pointer, *TEXT]
    fallible :document_set_uncited, %i[pointer pointer pointer size_t]
    function :document_citation_count, [:pointer], :size_t
    fallible :document_push_citation, %i[pointer pointer]
    fallible :document_insert_citation, %i[pointer size_t pointer]
    fallible :document_replace_citation, %i[pointer size_t pointer]
    fallible :document_remove_citation, %i[pointer size_t]
    fallible :document_move_citation, %i[pointer size_t size_t]
    fallible :document_set_note, %i[pointer size_t uint32]
    fallible :document_update, %i[pointer pointer], slow: true
    function :document_citation, %i[pointer size_t pointer], :pointer
    fallible :document_citations, %i[pointer pointer]
    fallible :document_bibliography, %i[pointer pointer pointer]
    fallible :document_labels, %i[pointer pointer]
    fallible :document_render_citation, %i[pointer pointer pointer], slow: true
    fallible :document_render_each_json, [:pointer, *TEXT, :pointer, :pointer, :pointer],
             slow: true
    function :document_free, [:pointer], :void, **SLOW

    function :changes_citations, %i[pointer pointer], :pointer
    function :changes_citation_texts, [:pointer], :pointer
    function :changes_entries, %i[pointer pointer], :pointer
    function :changes_entry_texts, [:pointer], :pointer
    function :changes_order, [:pointer], :bool
    function :changes_free, [:pointer], :void

    fallible :runs_parse, [*TEXT, :pointer]
    function :runs_texts, [:pointer], :pointer
    function :runs_looks, [:pointer], :pointer
    function :runs_links, [:pointer], :pointer
    function :runs_free, [:pointer], :void

    # Handles that the garbage collector frees.
    %w[Style Locale Document].each do |kind|
      free = :"#{kind.downcase}_free"
      const_set(:"#{kind}Handle", Class.new(FFI::AutoPointer) do
        define_singleton_method(:release) { |address| Library.public_send(free, address) }
      end)
    end

    ERRORS = { 1 => SyntaxError, 2 => InvalidError, 3 => LimitError }.freeze

    class << self
      # Returns the pointer and the length of a text or of bytes.
      def text(value)
        return [nil, 0] if value.nil?

        # The copy is only made when somebody changes the original.
        value = value.encoding == Encoding::BINARY ? value.dup : value.encode(Encoding::UTF_8)
        [value, value.bytesize]
      end

      # Calls a function that makes a handle and returns it.
      def make(name, *values)
        place = FFI::MemoryPointer.new(:pointer)
        public_send(name, *values, place)
        place.read_pointer
      end

      # Copies a text that belongs to a handle.
      def string(name, *values)
        length = FFI::MemoryPointer.new(:size_t)
        address = public_send(name, *values, length)
        utf8(address, length.read(:size_t)) unless address.null?
      end

      # Copies all texts of a list.
      def texts(list)
        count = texts_count(list)
        ends = numbers(texts_offsets(list), count + 1)
        all = utf8(texts_data(list, nil), ends.last)
        ends.each_cons(2).map { |start, stop| all.byteslice(start, stop - start) }
      end

      # Copies all texts of a new list and frees it.
      def take(list)
        texts(list)
      ensure
        texts_free(list)
      end

      # Calls a function that makes several lists of texts.
      def lists(count, name, *values)
        places = Array.new(count) { FFI::MemoryPointer.new(:pointer) }
        public_send(name, *values, *places)
        places.map { |place| take(place.read_pointer) }
      end

      # Copies positions that belong to a handle.
      def positions(name, handle)
        count = FFI::MemoryPointer.new(:size_t)
        address = public_send(name, handle, count)
        numbers(address, count.read(:size_t))
      end

      private

      def numbers(address, count)
        count.zero? ? [] : address.read_array_of_uint64(count)
      end

      def utf8(address, length)
        length.zero? ? +"" : address.read_bytes(length).force_encoding(Encoding::UTF_8)
      end

      def fail_with(status, error)
        message = string(:error_message, error) || "unknown error"
        place = FFI::MemoryPointer.new(:size_t)
        offset = place.read(:size_t) if error_offset(error, place)
        error_free(error)
        kind = ERRORS[status]
        raise kind.new(message, offset:) if kind

        raise (status == 4 ? ArgumentError : RuntimeError), message
      end
    end
  end
  private_constant :Library
end
