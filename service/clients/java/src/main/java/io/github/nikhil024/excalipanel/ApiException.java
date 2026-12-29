package io.github.nikhil024.excalipanel;

import com.fasterxml.jackson.databind.JsonNode;

/** The server said no. {@link #error} is for programs, and the message for people. */
public class ApiException extends RuntimeException {
    private static final long serialVersionUID = 1;

    public final int status;
    /** Such as {@code not-found}. It doesn't change, unlike the message. */
    public final String error;
    /** All that the server said. */
    public final transient JsonNode details;

    ApiException(int status, String error, String message, JsonNode details) {
        super(message);
        this.status = status;
        this.error = error;
        this.details = details;
    }

    static ApiException of(int status, JsonNode v) {
        String error = v == null ? "unknown" : v.path("error").asText("unknown");
        String message = v == null ? "The server said " + status : v.path("message").asText("The server said " + status);
        return switch (status) {
            case 401 -> new SignIn(status, error, message, v);
            case 403 -> new NotAllowed(status, error, message, v);
            case 404 -> new NotFound(status, error, message, v);
            case 409, 410 -> new Conflict(status, error, message, v);
            case 422 -> new Wrong(status, error, message, v);
            case 429 -> new TooMany(status, error, message, v);
            default -> new ApiException(status, error, message, v);
        };
    }

    /** There's no key, or it doesn't work any more. */
    public static final class SignIn extends ApiException {
        private static final long serialVersionUID = 1;

        SignIn(int s, String e, String m, JsonNode v) {
            super(s, e, m, v);
        }
    }

    /** The key can't do this. */
    public static final class NotAllowed extends ApiException {
        private static final long serialVersionUID = 1;

        NotAllowed(int s, String e, String m, JsonNode v) {
            super(s, e, m, v);
        }
    }

    /** It isn't there, or it isn't for this key. */
    public static final class NotFound extends ApiException {
        private static final long serialVersionUID = 1;

        NotFound(int s, String e, String m, JsonNode v) {
            super(s, e, m, v);
        }
    }

    /** It can't be done as things are. If the error is {@code both}, somebody else changed the same. */
    public static final class Conflict extends ApiException {
        private static final long serialVersionUID = 1;

        Conflict(int s, String e, String m, JsonNode v) {
            super(s, e, m, v);
        }
    }

    /** The model can't be like that. {@code details.wrong} says what and where. */
    public static final class Wrong extends ApiException {
        private static final long serialVersionUID = 1;

        Wrong(int s, String e, String m, JsonNode v) {
            super(s, e, m, v);
        }
    }

    /** Too much was asked for, and waiting didn't help. */
    public static final class TooMany extends ApiException {
        private static final long serialVersionUID = 1;

        TooMany(int s, String e, String m, JsonNode v) {
            super(s, e, m, v);
        }
    }
}
