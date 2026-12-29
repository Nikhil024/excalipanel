// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Where the small picture of something is. */
public final class Thumbnail extends Thing {
    /** The diagram or the flow. */
    public String id() {
        return read("id", String.class);
    }

    public Thumbnail id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Thumbnail name(String value) {
        put("name", value);
        return this;
    }

    /** The address of the picture on this server. */
    public String path() {
        return read("path", String.class);
    }

    public Thumbnail path(String value) {
        put("path", value);
        return this;
    }

    /** It's another one as soon as the picture looks different. */
    public String print() {
        return read("print", String.class);
    }

    public Thumbnail print(String value) {
        put("print", value);
        return this;
    }
}
