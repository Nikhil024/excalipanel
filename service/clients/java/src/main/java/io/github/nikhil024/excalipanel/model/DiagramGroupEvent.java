// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What another program is sent. `R` is the record as it is in the model. */
public final class DiagramGroupEvent extends Thing {
    public DiagramGroupTold data() {
        return read("data", DiagramGroupTold.class);
    }

    public DiagramGroupEvent data(DiagramGroupTold value) {
        put("data", value);
        return this;
    }

    /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
    public String timestamp() {
        return read("timestamp", String.class);
    }

    public DiagramGroupEvent timestamp(String value) {
        put("timestamp", value);
        return this;
    }

    /** Such as `object.changed`. */
    public String type() {
        return read("type", String.class);
    }

    public DiagramGroupEvent type(String value) {
        put("type", value);
        return this;
    }
}
