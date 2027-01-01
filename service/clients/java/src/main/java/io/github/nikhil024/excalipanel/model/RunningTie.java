// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What somebody said about a thing: which object it is, or why it's left out. One of the two. */
public final class RunningTie extends Thing {
    public String left() {
        return read("left", String.class);
    }

    public RunningTie left(String value) {
        put("left", value);
        return this;
    }

    public String of() {
        return read("of", String.class);
    }

    public RunningTie of(String value) {
        put("of", value);
        return this;
    }
}
