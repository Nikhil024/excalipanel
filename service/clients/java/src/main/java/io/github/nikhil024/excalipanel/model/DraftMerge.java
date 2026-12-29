// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class DraftMerge extends Thing {
    /** One for each of `toDecide`. */
    public List<DraftChoice> choices() {
        return readList("choices", DraftChoice.class);
    }

    public DraftMerge choices(List<DraftChoice> value) {
        put("choices", value);
        return this;
    }

    /** Only tells what would be left to decide with these choices. One can lead to another. */
    public Boolean preview() {
        return read("preview", Boolean.class);
    }

    public DraftMerge preview(Boolean value) {
        put("preview", value);
        return this;
    }

    /** As they were in the draft that you looked at. If something was changed since, it isn't merged. */
    public Reviewed reviewed() {
        return read("reviewed", Reviewed.class);
    }

    public DraftMerge reviewed(Reviewed value) {
        put("reviewed", value);
        return this;
    }
}
