import { environmentManager, notifyManager } from "@tanstack/query-core";
import { batch } from "nsh";

environmentManager.setIsServer(() => false);

notifyManager.setBatchNotifyFunction(batch);
