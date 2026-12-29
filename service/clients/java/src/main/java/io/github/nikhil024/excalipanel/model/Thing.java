package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.annotation.JsonValue;
import com.fasterxml.jackson.databind.DeserializationFeature;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Something as it's in JSON. What this version of the client doesn't know stays in it, and there's a difference between a field that's null and
 * one that isn't there: a change only touches what's there, and null brings back what it is by default.
 */
public abstract class Thing {
    private static final ObjectMapper JSON = new ObjectMapper()
            .configure(DeserializationFeature.READ_UNKNOWN_ENUM_VALUES_USING_DEFAULT_VALUE, true)
            .configure(DeserializationFeature.USE_BIG_DECIMAL_FOR_FLOATS, false);

    private ObjectNode json = JSON.createObjectNode();

    /** Makes one of what the server sent. */
    public static <T extends Thing> T of(ObjectNode json, Class<T> type) {
        try {
            T t = type.getDeclaredConstructor().newInstance();
            ((Thing) t).json = json;
            return t;
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(type + " can't be made", e);
        }
    }

    /** All of it. Changing it changes this. */
    @JsonValue
    public final ObjectNode json() {
        return json;
    }

    /** Whether a field is there, also if it's null. */
    public final boolean has(String field) {
        return json.has(field);
    }

    /** Takes a field out, so that it isn't sent. */
    public final void leaveOut(String field) {
        json.remove(field);
    }

    protected final void put(String field, Object value) {
        if (value instanceof Enum<?> e && e.name().equals("UNKNOWN_TO_CLIENT")) {
            throw new IllegalArgumentException("This client doesn't know what " + field + " is, so it can't send it");
        }
        json.set(field, JSON.valueToTree(value));
    }

    protected final JsonNode node(String field) {
        return json.get(field);
    }

    protected final <T> T read(String field, Class<T> type) {
        return value(json.get(field), type);
    }

    protected final <T> List<T> readList(String field, Class<T> type) {
        JsonNode n = json.get(field);
        if (n == null || n.isNull()) {
            return List.of();
        }
        List<T> all = new ArrayList<>();
        n.forEach(x -> all.add(value(x, type)));
        return all;
    }

    protected final <T> Map<String, T> readMap(String field, Class<T> type) {
        JsonNode n = json.get(field);
        if (n == null || n.isNull()) {
            return Map.of();
        }
        Map<String, T> all = new LinkedHashMap<>();
        n.properties().forEach(e -> all.put(e.getKey(), value(e.getValue(), type)));
        return all;
    }

    /** What a node is, as something of a type. */
    @SuppressWarnings("unchecked")
    public static <T> T value(JsonNode n, Class<T> type) {
        if (n == null || n.isNull()) {
            return null;
        }
        if (type == JsonNode.class) {
            return (T) n;
        }
        if (Thing.class.isAssignableFrom(type)) {
            if (!(n instanceof ObjectNode o)) {
                throw new IllegalArgumentException("This isn't a " + type.getSimpleName() + ": " + n.getNodeType());
            }
            return (T) of(o, (Class<? extends Thing>) type);
        }
        return JSON.convertValue(n, type);
    }

    @Override
    public final boolean equals(Object o) {
        return o != null && o.getClass() == getClass() && ((Thing) o).json.equals(json);
    }

    @Override
    public final int hashCode() {
        return json.hashCode();
    }

    @Override
    public final String toString() {
        return json.toString();
    }
}
