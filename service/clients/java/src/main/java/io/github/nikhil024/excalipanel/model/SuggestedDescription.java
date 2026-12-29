// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** It isn't in the model. If it's of use, change the connection with it. */
public final class SuggestedDescription extends Thing {
    /** Nothing if the model says too little, or for a preview. */
    public String description() {
        return read("description", String.class);
    }

    public SuggestedDescription description(String value) {
        put("description", value);
        return this;
    }

    /** The AI model that's asked. */
    public String model() {
        return read("model", String.class);
    }

    public SuggestedDescription model(String value) {
        put("model", value);
        return this;
    }

    /** All that was sent, or would be. */
    public List<String> sent() {
        return readList("sent", String.class);
    }

    public SuggestedDescription sent(List<String> value) {
        put("sent", value);
        return this;
    }
}
