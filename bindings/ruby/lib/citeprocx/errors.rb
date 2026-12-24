# frozen_string_literal: true

module Citeprocx
  # Styles, locales or data that cannot be used.
  class Error < StandardError
    # The byte of the input at which the error is, if it is known.
    attr_reader :offset

    def initialize(message = nil, offset: nil)
      super(offset ? "#{message} (byte #{offset})" : message)
      @offset = offset
    end
  end

  # The input is not well-formed XML or JSON.
  class SyntaxError < Error; end

  # The input is well-formed, but wrong.
  class InvalidError < Error; end

  # The input exceeds one of the limits.
  class LimitError < Error; end
end
