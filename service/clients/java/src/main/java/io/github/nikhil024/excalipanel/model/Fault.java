// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What went wrong. */
public final class Fault extends Thing {
    /** With `both`: what somebody else changed too since the expected revision. */
    public List<JsonNode> both() {
        return readList("both", JsonNode.class);
    }

    public Fault both(List<JsonNode> value) {
        put("both", value);
        return this;
    }

    /** For programs: `sign-in`, `not-found`, `not-allowed`, `bad-request`, `conflict`, `wrong`, `both`, `behind`, `too-many`, `busy` or `broken`. */
    public String error() {
        return read("error", String.class);
    }

    public Fault error(String value) {
        put("error", value);
        return this;
    }

    /** For people. It can change. */
    public String message() {
        return read("message", String.class);
    }

    public Fault message(String value) {
        put("message", value);
        return this;
    }

    /** With `wrong`: what of the model can't be like this. */
    public Wrong wrong() {
        return read("wrong", Wrong.class);
    }

    public Fault wrong(Wrong value) {
        put("wrong", value);
        return this;
    }
}
