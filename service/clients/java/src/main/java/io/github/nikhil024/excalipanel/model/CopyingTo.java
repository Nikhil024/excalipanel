// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class CopyingTo extends Thing {
    /** Without it, it's called the same. */
    public String name() {
        return read("name", String.class);
    }

    public CopyingTo name(String value) {
        put("name", value);
        return this;
    }

    /** The organization that it's copied to. It has to be the one of the key in `X-Excalipanel-To-Key`. */
    public String organization() {
        return read("organization", String.class);
    }

    public CopyingTo organization(String value) {
        put("organization", value);
        return this;
    }
}
