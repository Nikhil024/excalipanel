// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An empty one, or one with a drawing. */
public final class NewBoardFields extends Thing {
    /** Whether it's only for those who are named, and for admins. Only a key for admins can see it after that. */
    public Boolean closed() {
        return read("closed", Boolean.class);
    }

    public NewBoardFields closed(Boolean value) {
        put("closed", value);
        return this;
    }

    /** What's in an Excalidraw file, with its images. */
    public JsonNode drawing() {
        return node("drawing");
    }

    public NewBoardFields drawing(JsonNode value) {
        put("drawing", value);
        return this;
    }

    /** Such as `Workshops / Spring`. */
    public String folder() {
        return read("folder", String.class);
    }

    public NewBoardFields folder(String value) {
        put("folder", value);
        return this;
    }

    /** The landscape that it goes into. Without one it's beside all of them. */
    public String landscape() {
        return read("landscape", String.class);
    }

    public NewBoardFields landscape(String value) {
        put("landscape", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewBoardFields name(String value) {
        put("name", value);
        return this;
    }
}
